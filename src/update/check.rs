use super::*;
pub(super) fn curl(args: &[&str]) -> Result<Vec<u8>, String> {
    let output = crate::subprocess::command("curl")
        .args([
            "-fsSL",
            "--proto",
            "=https",
            "-H",
            "User-Agent: AgentConductor",
        ])
        .args(args)
        .output()
        .map_err(|e| format!("curl: {e}"))?;
    if !output.status.success() {
        let error = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(if error.is_empty() {
            "download failed".into()
        } else {
            error
        });
    }
    Ok(output.stdout)
}

pub(super) fn latest() -> Result<Release, String> {
    let url = crate::update_source::api_url();
    let body = curl(&[
        "--max-time",
        "20",
        "-H",
        "Accept: application/vnd.github+json",
        &url,
    ])?;
    let value: Value = serde_json::from_slice(&body).map_err(|e| e.to_string())?;
    // The beta channel gets a list: the highest published version wins, drafts never count.
    let value = match value.as_array() {
        Some(list) => list
            .iter()
            .filter(|r| r["draft"] != true)
            .filter_map(|r| Some((version(r["tag_name"].as_str()?)?, r)))
            .max_by(|a, b| a.0.cmp(&b.0))
            .map(|(_, r)| r.clone())
            .ok_or("no release was found")?,
        None => value,
    };
    let tag = value["tag_name"]
        .as_str()
        .ok_or("the latest release has no tag")?;
    let assets = value["assets"].as_array().cloned().unwrap_or_default();
    let url_of = |asset: &Value| asset["browser_download_url"].as_str().map(str::to_owned);
    let asset = target().and_then(|target| {
        let prefix = format!("agentconductor-{target}-");
        assets.iter().find_map(|a| {
            let name = a["name"].as_str()?;
            (name.starts_with(&prefix) && name.ends_with(".zip"))
                .then(|| Some((name.to_owned(), url_of(a)?)))
                .flatten()
        })
    });
    let sums = assets
        .iter()
        .find(|a| a["name"] == "SHA256SUMS")
        .and_then(url_of);
    Ok(Release {
        tag: tag.to_owned(),
        page: value["html_url"].as_str().unwrap_or_default().to_owned(),
        notes: value["body"].as_str().unwrap_or_default().to_owned(),
        asset,
        sums,
    })
}
