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

/// Reads a release file (`latest.yml`, `latest-linux.yml`) and picks the installer ending in
/// `extension`. None when it is not one, or lists no such file under a plain name.
pub fn parse(yml: &str, extension: &str) -> Option<Release> {
    // Only the unindented keys; the `files` list repeats them.
    let value = |key: &str| yml.lines().find_map(|line| field(line, key));

    // Each entry of the list is a `- url:` line and the indented lines after it.
    let mut lines = yml.lines().map(str::trim);
    let file = lines.find_map(|line| {
        field(line.strip_prefix("- ")?, "url").filter(|name| {
            name.ends_with(extension)
                && name
                    .chars()
                    .all(|letter| letter.is_ascii_alphanumeric() || "._-".contains(letter))
        })
    })?;

    let entry: Vec<&str> = lines.take_while(|line| !line.starts_with("- ")).collect();
    let of_entry = |key: &str| entry.iter().find_map(|line| field(line, key));

    Some(Release {
        version: value("version")?.into(),
        file: file.into(),
        sha512: of_entry("sha512")?.into(),
        size: of_entry("size")?.parse().ok()?,
        staging: value("stagingPercentage").and_then(|share| share.parse().ok()),
    })
}

fn field<'a>(line: &'a str, key: &str) -> Option<&'a str> {
    line.strip_prefix(key)?
        .strip_prefix(':')
        .map(str::trim)
        .filter(|value| !value.is_empty())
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
