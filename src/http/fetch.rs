use reqwest::{blocking::Client, Url};

#[derive(Debug, Clone, PartialEq)]
pub struct FetchTextResponse {
    pub url: String,
    pub body: String,
}

pub fn fetch_html_response(url: &str) -> FetchTextResponse {
    let fallback_html = "<html><body><p>404 Not Found</p></body></html>".to_string();
    let normalized_url = normalize_entry_url(url).unwrap_or_default();

    if normalized_url.is_empty() {
        return FetchTextResponse {
            url: String::new(),
            body: fallback_html,
        };
    }

    match fetch_text_resource(&normalized_url) {
        Ok(response) => response,
        Err(err) => {
            println!("Error: {}", err);
            FetchTextResponse {
                url: normalized_url,
                body: fallback_html,
            }
        }
    }
}

pub fn fetch_text_resource(url: &str) -> Result<FetchTextResponse, String> {
    let url = normalize_resource_url(url).ok_or_else(|| format!("invalid url: {}", url))?;
    let response = http_client()
        .get(url.clone())
        .send()
        .map_err(|err| err.to_string())?;
    let final_url = response.url().to_string();
    let body = response.text().map_err(|err| err.to_string())?;

    Ok(FetchTextResponse {
        url: final_url,
        body,
    })
}

pub fn fetch_bytes_resource(url: &str) -> Result<(String, Vec<u8>), String> {
    let url = normalize_resource_url(url).ok_or_else(|| format!("invalid url: {}", url))?;
    let response = http_client()
        .get(url.clone())
        .send()
        .map_err(|err| err.to_string())?;
    let final_url = response.url().to_string();
    let bytes = response.bytes().map_err(|err| err.to_string())?;

    Ok((final_url, bytes.to_vec()))
}

pub fn resolve_url(base_url: &str, raw: &str) -> Option<String> {
    let raw = raw.trim();
    if raw.is_empty() {
        return None;
    }

    if let Ok(url) = Url::parse(raw) {
        return Some(url.to_string());
    }

    if raw.starts_with("//") {
        let scheme = Url::parse(base_url)
            .ok()
            .map(|url| url.scheme().to_string())
            .unwrap_or_else(|| "https".to_string());
        return Some(format!("{}:{}", scheme, raw));
    }

    if base_url.is_empty() {
        return normalize_entry_url(raw);
    }

    Url::parse(base_url)
        .ok()
        .and_then(|base| base.join(raw).ok())
        .map(|url| url.to_string())
}

fn normalize_entry_url(url: &str) -> Option<String> {
    let url = url.trim();
    if url.is_empty() {
        return None;
    }

    if let Ok(parsed) = Url::parse(url) {
        if parsed.has_host() || matches!(parsed.scheme(), "http" | "https") {
            return Some(parsed.to_string());
        }
    }

    Url::parse(&format!("http://{}", url))
        .ok()
        .map(|url| url.to_string())
}

fn normalize_resource_url(url: &str) -> Option<String> {
    let url = url.trim();
    let parsed = Url::parse(url).ok()?;
    match parsed.scheme() {
        "http" | "https" => Some(parsed.to_string()),
        _ => None,
    }
}

fn http_client() -> Client {
    Client::builder()
        .user_agent("KurtBrowser/0.1")
        .build()
        .expect("failed to create http client")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_resolve_url_absolute() {
        assert_eq!(
            resolve_url(
                "https://example.com/foo/index.html",
                "https://cdn.example.com/app.css"
            ),
            Some("https://cdn.example.com/app.css".to_string())
        );
    }

    #[test]
    fn test_resolve_url_relative() {
        assert_eq!(
            resolve_url("https://example.com/foo/index.html", "../app.css"),
            Some("https://example.com/app.css".to_string())
        );
    }

    #[test]
    fn test_resolve_url_scheme_relative() {
        assert_eq!(
            resolve_url(
                "https://example.com/foo/index.html",
                "//cdn.example.com/app.css"
            ),
            Some("https://cdn.example.com/app.css".to_string())
        );
    }

    #[test]
    fn test_normalize_entry_url() {
        assert_eq!(
            normalize_entry_url("localhost:3000"),
            Some("http://localhost:3000/".to_string())
        );
    }
}
