//! A short-lived Windows pseudoconsole. No model turn, server or permission approval.
use crate::{plan::AgentProfile, process::windows_job::Job, quota::Snapshot};
use std::{
    fs::File,
    io::{Read, Write},
    os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle},
    path::{Path, PathBuf},
    ptr::{null, null_mut},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
use windows_sys::Win32::{
    Foundation::HANDLE,
    System::{
        Console::{COORD, ClosePseudoConsole, CreatePseudoConsole, HPCON},
        Pipes::CreatePipe,
        Threading::{
            CREATE_NEW_PROCESS_GROUP, CREATE_SUSPENDED, CREATE_UNICODE_ENVIRONMENT, CreateProcessW,
            DeleteProcThreadAttributeList, EXTENDED_STARTUPINFO_PRESENT, GetExitCodeProcess,
            InitializeProcThreadAttributeList, PROC_THREAD_ATTRIBUTE_PSEUDOCONSOLE,
            PROCESS_INFORMATION, ResumeThread, STARTF_USESTDHANDLES, STARTUPINFOEXW,
            UpdateProcThreadAttribute, WaitForSingleObject,
        },
    },
};
fn wide(s: &std::ffi::OsStr) -> Vec<u16> {
    use std::os::windows::ffi::OsStrExt;
    s.encode_wide().chain(Some(0)).collect()
}
fn pipe() -> Result<(OwnedHandle, OwnedHandle), String> {
    let (mut read, mut write): (HANDLE, HANDLE) = (null_mut(), null_mut());
    // SAFETY: both out-pointers are valid, writable HANDLEs and the default security attributes are null.
    if unsafe { CreatePipe(&mut read, &mut write, null(), 0) } == 0 {
        return Err(crate::ui::messages::text("failure.claude.pipe_failed").into());
    }
    // SAFETY: CreatePipe succeeded, so `read` and `write` are open handles that nothing else owns.
    Ok(unsafe {
        (
            OwnedHandle::from_raw_handle(read),
            OwnedHandle::from_raw_handle(write),
        )
    })
}
struct Console(HPCON);
impl Drop for Console {
    fn drop(&mut self) {
        // SAFETY: `self.0` is the pseudoconsole created by `Session::open`, closed once by its owner.
        unsafe { ClosePseudoConsole(self.0) }
    }
}
struct Attributes(Vec<usize>, bool);
impl Attributes {
    fn new(console: HPCON) -> Result<Self, String> {
        let mut size = 0;
        // SAFETY: a null list only asks for the required size, which is written to `size`.
        unsafe { InitializeProcThreadAttributeList(null_mut(), 1, 0, &mut size) };
        if size == 0 {
            return Err(crate::ui::messages::text("failure.claude.attributes_missing").into());
        }
        let mut a = Self(vec![0; size.div_ceil(std::mem::size_of::<usize>())], false);
        // SAFETY: the buffer holds at least `size` bytes, aligned as usize, and is initialized exactly once.
        if unsafe { InitializeProcThreadAttributeList(a.0.as_mut_ptr().cast(), 1, 0, &mut size) }
            == 0
        {
            return Err(crate::ui::messages::text("failure.claude.attributes_failed").into());
        }
        a.1 = true;
        // SAFETY: the list was initialized above and outlives the attribute; the PSEUDOCONSOLE attribute takes the HPCON value itself, with its size.
        if unsafe {
            UpdateProcThreadAttribute(
                a.0.as_mut_ptr().cast(),
                0,
                PROC_THREAD_ATTRIBUTE_PSEUDOCONSOLE as usize,
                console as *const _,
                std::mem::size_of::<HPCON>(),
                null_mut(),
                null(),
            )
        } == 0
        {
            return Err(crate::ui::messages::text("failure.claude.pseudoconsole_binding").into());
        }
        Ok(a)
    }
}
impl Drop for Attributes {
    fn drop(&mut self) {
        if self.1 {
            // SAFETY: `self.1` is set only after the list was initialized, so it is deleted exactly once.
            unsafe { DeleteProcThreadAttributeList(self.0.as_mut_ptr().cast()) }
        }
    }
}
struct Session {
    job: Job,
    process: OwnedHandle,
    console: Option<Console>,
    input: File,
    receiver: Option<mpsc::Receiver<Vec<u8>>>,
    reader: Option<std::thread::JoinHandle<()>>,
    overflow: Arc<AtomicBool>,
    pid: u32,
}
impl Session {
    fn open(p: &AgentProfile, cwd: &Path, dir: &Path) -> Result<Self, String> {
        let (ir, iw) = pipe()?;
        let (or, ow) = pipe()?;
        let mut hpc = 0;
        // SAFETY: the two pipe handles are open and owned here, and `hpc` is a valid out-pointer.
        let hr = unsafe {
            CreatePseudoConsole(
                COORD { X: 160, Y: 50 },
                ir.as_raw_handle(),
                ow.as_raw_handle(),
                0,
                &mut hpc,
            )
        };
        if hr < 0 {
            return Err(crate::ui::messages::render(
                "failure.claude.conpty",
                &[("code", &format!("{hr:#x}"))],
            ));
        }
        let console = Console(hpc);
        drop(ir);
        drop(ow);
        let executable = crate::executable::resolve(&p.executable)
            .unwrap_or_else(|| PathBuf::from(&p.executable));
        let settings = dir.join("quota-safety.json");
        std::fs::write(&settings, br#"{"disableAllHooks":true}"#).map_err(|e| e.to_string())?;
        let settings = settings.to_str().ok_or(crate::ui::messages::text(
            "failure.claude.settings_encoding",
        ))?;
        if settings.contains(['\r', '\n', '\0', '"', '%', '!', '^', '&', '|', '<', '>']) {
            return Err(crate::ui::messages::text("failure.claude.settings_path").into());
        }
        let flags = format!(
            r#"--ax-screen-reader --tools "" --strict-mcp-config --setting-sources "" --settings "{settings}""#
        );
        let name = executable
            .to_str()
            .ok_or(crate::ui::messages::text(
                "failure.claude.executable_encoding",
            ))?
            .to_owned();
        if name.contains(['\r', '\n', '\0', '"']) {
            return Err(crate::ui::messages::text("failure.claude.executable_path").into());
        }
        let batch = executable
            .extension()
            .and_then(|s| s.to_str())
            .is_some_and(|s| s.eq_ignore_ascii_case("cmd") || s.eq_ignore_ascii_case("bat"));
        let (application, command) = if batch {
            if name.contains(['%', '!', '^', '&', '|', '<', '>']) {
                return Err(crate::ui::messages::text("failure.claude.batch_path").into());
            }
            let app = PathBuf::from(
                std::env::var_os("SystemRoot")
                    .ok_or(crate::ui::messages::text("failure.claude.system_root"))?,
            )
            .join("System32")
            .join("cmd.exe");
            (
                app.clone(),
                format!("cmd.exe /d /s /c \"\"{name}\" {flags}\""),
            )
        } else {
            (executable, format!("\"{name}\" {flags}"))
        };
        let mut env: std::collections::BTreeMap<String, (String, String)> = std::env::vars()
            .filter(|(k, _)| !super::session_env::is_session_marker(k))
            .map(|(k, v)| (k.to_ascii_lowercase(), (k, v)))
            .collect();
        for (k, v) in &p.environment {
            env.insert(k.to_ascii_lowercase(), (k.clone(), v.clone()));
        }
        env.remove("anthropic_api_key");
        let mut block = Vec::<u16>::new();
        for (_, (k, v)) in env {
            if k.contains('\0') || v.contains('\0') {
                return Err(crate::ui::messages::text("failure.claude.environment_invalid").into());
            }
            block.extend(format!("{k}={v}").encode_utf16());
            block.push(0);
        }
        block.push(0);
        let mut attrs = Attributes::new(hpc)?;
        // SAFETY: STARTUPINFOEXW is a plain C struct, valid when all-zero.
        let mut si: STARTUPINFOEXW = unsafe { std::mem::zeroed() };
        si.StartupInfo.cb = std::mem::size_of::<STARTUPINFOEXW>() as u32;
        // Null standard handles force ConPTY bindings instead of inheriting redirected
        // coordinator handles (Microsoft terminal discussion #15814).
        si.StartupInfo.dwFlags = STARTF_USESTDHANDLES;
        si.lpAttributeList = attrs.0.as_mut_ptr().cast();
        // SAFETY: PROCESS_INFORMATION is a plain C struct of handles and ids, valid when all-zero.
        let mut pi: PROCESS_INFORMATION = unsafe { std::mem::zeroed() };
        let app = wide(application.as_os_str());
        let mut cmd = wide(std::ffi::OsStr::new(&command));
        // DD-94: cmd.exe rejects \\?\ working directories and falls back to System32.
        let dir = wide(&crate::git::git_path(cwd.as_os_str()));
        let job = Job::new()?;
        // SAFETY: `app`, `cmd`, `block` and `dir` are NUL-terminated UTF-16 buffers that outlive the call, the attribute list in `si` is initialized, and `pi` is writable.
        if unsafe {
            CreateProcessW(
                app.as_ptr(),
                cmd.as_mut_ptr(),
                null(),
                null(),
                0,
                EXTENDED_STARTUPINFO_PRESENT
                    | CREATE_UNICODE_ENVIRONMENT
                    | CREATE_SUSPENDED
                    | CREATE_NEW_PROCESS_GROUP,
                block.as_ptr().cast(),
                dir.as_ptr(),
                &si.StartupInfo,
                &mut pi,
            )
        } == 0
        {
            return Err(crate::ui::messages::render(
                "failure.claude.process_start",
                &[("error", &std::io::Error::last_os_error().to_string())],
            ));
        }
        // SAFETY: CreateProcessW succeeded, so `hProcess` is an open handle that only this value owns.
        let process = unsafe { OwnedHandle::from_raw_handle(pi.hProcess) };
        // SAFETY: CreateProcessW succeeded, so `hThread` is an open handle that only this value owns.
        let thread = unsafe { OwnedHandle::from_raw_handle(pi.hThread) };
        // Adopt before resume; a failed assignment must never leave the suspended child alive.
        if let Err(e) = job.assign(process.as_raw_handle()) {
            // SAFETY: `process` is an open handle to the suspended child that this value owns.
            unsafe {
                windows_sys::Win32::System::Threading::TerminateProcess(process.as_raw_handle(), 1)
            };
            return Err(e);
        }
        // SAFETY: `thread` is the open main-thread handle of the child created suspended.
        if unsafe { ResumeThread(thread.as_raw_handle()) } == u32::MAX {
            return Err(crate::ui::messages::text("failure.claude.process_resume").into());
        }
        let (tx, rx) = mpsc::sync_channel(8);
        let overflow = Arc::new(AtomicBool::new(false));
        let full = overflow.clone();
        let mut output = File::from(or);
        let reader = std::thread::spawn(move || {
            let mut buf = [0; 8192];
            while let Ok(n) = output.read(&mut buf) {
                if n == 0 {
                    break;
                }
                if let Err(mpsc::TrySendError::Full(_)) = tx.try_send(buf[..n].to_vec()) {
                    full.store(true, Ordering::Release);
                }
            }
        });
        Ok(Self {
            job,
            process,
            console: Some(console),
            input: File::from(iw),
            receiver: Some(rx),
            reader: Some(reader),
            overflow,
            pid: pi.dwProcessId,
        })
    }
    fn finish(&mut self) -> Option<i32> {
        self.job.terminate();
        // SAFETY: `self.process` is an open process handle owned by the session.
        unsafe { WaitForSingleObject(self.process.as_raw_handle(), 3000) };
        let mut code = 0;
        // SAFETY: `self.process` is an open process handle and `code` is a valid, writable u32.
        let ok = unsafe { GetExitCodeProcess(self.process.as_raw_handle(), &mut code) };
        drop(self.console.take());
        drop(self.receiver.take());
        if let Some(t) = self.reader.take() {
            let _ = t.join();
        }
        if ok == 0 { None } else { Some(code as i32) }
    }
}
impl Drop for Session {
    fn drop(&mut self) {
        self.finish();
    }
}
mod query;
pub use query::query_claude_within;
