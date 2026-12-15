use super::*;

pub fn scan(root: &Path) -> Result<BTreeMap<String, FileState>, String> {
    scan_with_ignored(root, |_| {})
}

pub(super) fn scan_with_ignored(
    root: &Path,
    mut ignored: impl FnMut(&str),
) -> Result<BTreeMap<String, FileState>, String> {
    let metadata = fs::symlink_metadata(root).map_err(|e| e.to_string())?;
    if !ordinary(&metadata) || !metadata.is_dir() {
        return Err("original folder alias is unsupported".into());
    }
    fn source_name(root: &Path, path: &Path) -> Result<String, String> {
        let relative = path.strip_prefix(root).map_err(|e| e.to_string())?;
        let name = relative.to_str().ok_or("folder paths must be UTF-8")?;
        Ok(if cfg!(windows) {
            name.replace('\\', "/")
        } else {
            name.to_owned()
        })
    }
    fn walk(
        root: &Path,
        path: &Path,
        files: &mut BTreeMap<String, FileState>,
        total: &mut u64,
        ignored: &mut impl FnMut(&str),
    ) -> Result<(), String> {
        let target_output = has_target_build_manifest(path);
        if target_output {
            // Reserve the conventional output path even before the build creates it.
            ignored(&format!("{}/", source_name(root, &path.join("target"))?));
        }
        for entry in fs::read_dir(path).map_err(|e| e.to_string())? {
            let entry = entry.map_err(|e| e.to_string())?;
            let name = entry
                .file_name()
                .into_string()
                .map_err(|_| "folder paths must be UTF-8")?;
            let path = entry.path();
            if excluded_name(&name) {
                ignored(&source_name(root, &path)?);
                continue;
            }
            let metadata = fs::symlink_metadata(&path).map_err(|e| e.to_string())?;
            if !ordinary(&metadata) {
                return Err(format!(
                    "folder aliases are unsupported: {}",
                    path.display()
                ));
            }
            if target_output && metadata.is_dir() && name.eq_ignore_ascii_case("target") {
                if name != "target" {
                    ignored(&format!("{}/", source_name(root, &path)?));
                }
                continue;
            }
            // A workspace's goal folder (marked by slugs::create_tree) is not project source.
            if metadata.is_dir() && path.join(crate::slugs::MARKER).is_file() {
                ignored(&source_name(root, &path)?);
                continue;
            }
            if metadata.is_dir() {
                walk(root, &path, files, total, ignored)?;
            } else {
                let value = state(&path)?.ok_or("folder file vanished during snapshot")?;
                *total += value.bytes;
                if files.len() >= MAX_FILES || *total > MAX_TOTAL {
                    return Err(
                        "folder snapshot exceeds 10,000 files or 256 MiB; use a Git project".into(),
                    );
                }
                files.insert(source_name(root, &path)?, value);
            }
        }
        Ok(())
    }
    let mut files = BTreeMap::new();
    walk(root, root, &mut files, &mut 0, &mut ignored)?;
    Ok(files)
}
