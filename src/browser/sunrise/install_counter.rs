//! The registry's count of collection installs. Each collection may name a counter: a GitHub
//! release asset whose download count is the number of times the collection was installed. A
//! launcher that installs a collection fetches it once, in the background, and ignores whatever
//! comes back; nothing about the player is sent beyond the request itself.
use std::time::Duration;

/// How long a counter request may take before it is dropped.
const TIMEOUT: Duration = Duration::from_secs(10);

/// Whether `url` is the counter for collection `collection`: an HTTPS GitHub release asset at
/// `/releases/download/collection-installs/<collection>`, short and without whitespace. Anything
/// else in the index is never fetched.
pub fn valid_counter(collection: &str, url: &str) -> bool {
    let Some(path) = url.strip_prefix("https://github.com/") else {
        return false;
    };
    let suffix = format!("/releases/download/collection-installs/{collection}");
    let Some(repository) = path.strip_suffix(suffix.as_str()) else {
        return false;
    };
    let mut parts = repository.split('/');
    let (Some(owner), Some(repo), None) = (parts.next(), parts.next(), parts.next()) else {
        return false;
    };
    url.len() < 300
        && !collection.is_empty()
        && !url.chars().any(char::is_whitespace)
        && !owner.is_empty()
        && !repo.is_empty()
        && !url.contains(['?', '#'])
}

/// Counts one install of `collection` when `url` is its counter: a GET on a background thread
/// that follows the redirect to the asset, drops the answer unread and ignores every failure, so
/// the install never waits on it.
pub fn count(collection: &str, url: &str) {
    if !valid_counter(collection, url) {
        return;
    }
    let url = url.to_owned();
    std::thread::spawn(move || {
        let Ok(agent) = crate::proxy::agent("collection-installs", &url, |builder| {
            builder.timeout(TIMEOUT).redirects(5)
        }) else {
            return;
        };
        let _ = agent
            .get(&url)
            .set("User-Agent", crate::proxy::USER_AGENT)
            .call();
    });
}

#[cfg(test)]
mod tests;
