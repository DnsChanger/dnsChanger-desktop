//! The release file the app and the 2.3.x updater both read.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Release {
    pub version: String,
    /// The installer's file name, next to the release file.
    pub file: String,
    /// Base64.
    pub sha512: String,
    pub size: u64,
    /// The percentage of installs the release is offered to; all of them when absent.
    pub staging: Option<u8>,
}

/// Reads `latest.yml`. None when it is not one, or names anything but a plain `.exe`.
pub fn parse(yml: &str) -> Option<Release> {
    // Only the unindented keys; the `files` list repeats them.
    let value = |key: &str| {
        yml.lines().find_map(|line| {
            line.strip_prefix(key)?
                .strip_prefix(':')
                .map(str::trim)
                .filter(|value| !value.is_empty())
        })
    };

    let file = value("path")?;
    let plain = file
        .chars()
        .all(|letter| letter.is_ascii_alphanumeric() || "._-".contains(letter));

    if !plain || !file.ends_with(".exe") {
        return None;
    }

    let size = yml
        .lines()
        .find_map(|line| line.trim().strip_prefix("size:"))?
        .trim()
        .parse()
        .ok()?;

    Some(Release {
        version: value("version")?.into(),
        file: file.into(),
        sha512: value("sha512")?.into(),
        size,
        staging: value("stagingPercentage").and_then(|share| share.parse().ok()),
    })
}

/// Whether this install, sitting in `bucket` (0 to 99), should take the release.
pub fn offered(release: &Release, current: &str, bucket: u8) -> bool {
    let newer = matches!(
        (numbers(&release.version), numbers(current)),
        (Some(new), Some(old)) if new > old
    );

    newer && bucket < release.staging.unwrap_or(100)
}

fn numbers(version: &str) -> Option<[u64; 3]> {
    let mut parts = version.split('.').map(|part| part.parse().ok());
    let numbers = [parts.next()??, parts.next()??, parts.next()??];

    parts.next().is_none().then_some(numbers)
}
