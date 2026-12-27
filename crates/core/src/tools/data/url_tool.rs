// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 M-Tre Consulting

//! URL inspector: split a URL into its components with decoded query parameters.

use url::Url;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UrlParts {
    pub scheme: String,
    pub username: String,
    pub host: String,
    pub port: String,
    pub path: String,
    pub fragment: String,
    pub params: Vec<(String, String)>,
    /// The URL as browsers would normalise it.
    pub normalized: String,
    /// The same URL without common tracking parameters, or empty if there were none.
    pub cleaned: String,
}

fn is_tracking(key: &str) -> bool {
    let k = key.to_ascii_lowercase();
    k.starts_with("utm_")
        || matches!(k.as_str(), "fbclid" | "gclid" | "dclid" | "msclkid" | "yclid" | "igshid" | "mc_eid" | "mc_cid" | "_hsenc" | "_hsmi")
}

pub fn inspect(input: &str) -> Result<UrlParts, String> {
    let text = input.trim();
    if text.is_empty() {
        return Err("Enter a URL".into());
    }
    let url = if text.contains("://") || text.starts_with("mailto:") || text.starts_with("data:") {
        Url::parse(text)
    } else {
        Url::parse(&format!("https://{text}"))
    }
    .map_err(|e| format!("Not a valid URL: {e}"))?;

    let params: Vec<(String, String)> = url.query_pairs().into_owned().collect();
    let cleaned = if params.iter().any(|(k, _)| is_tracking(k)) {
        let mut u = url.clone();
        let keep: Vec<_> = params.iter().filter(|(k, _)| !is_tracking(k)).collect();
        if keep.is_empty() {
            u.set_query(None);
        } else {
            u.query_pairs_mut().clear().extend_pairs(keep.iter().map(|(k, v)| (k, v)));
        }
        u.to_string()
    } else {
        String::new()
    };
    let port = match (url.port(), url.port_or_known_default()) {
        (Some(p), _) => p.to_string(),
        (None, Some(p)) => format!("{p} (default)"),
        _ => String::new(),
    };
    Ok(UrlParts {
        scheme: url.scheme().to_string(),
        username: url.username().to_string(),
        host: url.host_str().unwrap_or("").to_string(),
        port,
        path: super::encoder::percent_decode(url.path()).unwrap_or_else(|_| url.path().to_string()),
        fragment: url.fragment().unwrap_or("").to_string(),
        params,
        normalized: url.to_string(),
        cleaned,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_components() {
        let u = inspect("https://user@api.example.com:8443/v1/caf%C3%A9?q=a%20b&tag=x+y#top").unwrap();
        assert_eq!((u.host.as_str(), u.port.as_str(), u.path.as_str()), ("api.example.com", "8443", "/v1/café"));
        assert_eq!(u.params, vec![("q".into(), "a b".into()), ("tag".into(), "x y".into())]);
        assert_eq!((u.username.as_str(), u.fragment.as_str()), ("user", "top"));
        assert!(u.cleaned.is_empty());
    }

    #[test]
    fn assumes_https_and_strips_trackers() {
        let u = inspect("example.com/?utm_source=x&id=7&fbclid=abc").unwrap();
        assert_eq!(u.scheme, "https");
        assert_eq!(u.port, "443 (default)");
        assert_eq!(u.cleaned, "https://example.com/?id=7");
        assert_eq!(inspect("https://example.com/?gclid=1").unwrap().cleaned, "https://example.com/");
        assert!(inspect("http://").is_err());
    }
}
