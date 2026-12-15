use super::{Release, current, is_newer, version};

/// GitHub #1306: a re-release of this build's version whose archive names another commit.
pub(super) fn rebuilt(tag: &str, asset: Option<&str>, current: &str, commit: &str) -> bool {
    let hash = asset
        .and_then(|name| name.strip_suffix(".zip"))
        .and_then(|name| name.rsplit_once('-'))
        .map(|(_, hash)| hash);
    // A build from uncommitted source has no commit to compare, so it never claims a rebuild.
    let known = commit.len() == 40 && commit.bytes().all(|b| b.is_ascii_hexdigit());
    matches!((version(tag), version(current)), (Some(a), Some(b)) if a == b)
        && known
        && hash.is_some_and(|hash| {
            hash.len() >= 7
                && hash.bytes().all(|b| b.is_ascii_hexdigit())
                && !commit.starts_with(hash)
        })
}

/// The update the page offers: a newer version, or this version rebuilt from another commit.
pub(super) fn offered(release: &Release) -> bool {
    is_newer(&release.tag) || rebuild(release)
}

pub(super) fn rebuild(release: &Release) -> bool {
    rebuilt(
        &release.tag,
        release.asset.as_ref().map(|(name, _)| name.as_str()),
        &current(),
        env!("AC_BUILD_COMMIT"),
    )
}
