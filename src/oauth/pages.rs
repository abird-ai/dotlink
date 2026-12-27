//! Consent and error responses share one HTML escape and header policy.
use axum::{
    http::{
        HeaderValue, StatusCode,
        header::{
            CACHE_CONTROL, CONTENT_SECURITY_POLICY, REFERRER_POLICY, X_CONTENT_TYPE_OPTIONS,
            X_FRAME_OPTIONS,
        },
    },
    response::{Html, IntoResponse, Response},
};

use super::{PendingAuthorization, sanitize_client_name};

pub(super) fn authorization_page(
    request_id: &str,
    request: &PendingAuthorization,
    error: Option<&str>,
) -> Response {
    let client = request
        .client_name
        .as_deref()
        .map(sanitize_client_name)
        .unwrap_or_else(|| request.client_id.clone());
    let error = error
        .map(|message| format!(r#"<p class="error">{}</p>"#, html_escape(message)))
        .unwrap_or_default();
    let body = format!(
        r#"<!doctype html><html><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>abird dotlink authorization</title><style>body{{font:16px system-ui,sans-serif;max-width:560px;margin:10vh auto;padding:0 20px;color:#171717}}h1{{font-size:24px}}code{{word-break:break-all}}input,button{{font:inherit;padding:10px;margin-top:8px}}input{{width:100%;box-sizing:border-box}}button{{margin-right:8px}}.muted{{color:#666}}.error{{color:#b00020}}</style></head><body><h1>abird dotlink</h1><p><strong>{}</strong> is requesting access to this dotlink MCP server.</p><p class="muted">Client ID: <code>{}</code></p><p class="muted">Redirect: <code>{}</code></p><p class="muted">Resource: <code>{}</code></p><p class="muted">Scope: <code>{}</code></p>{}<form method="post" action="/oauth/authorize"><input type="hidden" name="request_id" value="{}"><label>Owner password<input type="password" name="password" autocomplete="current-password" required autofocus></label><div><button type="submit" name="decision" value="allow">Allow</button><button type="submit" name="decision" value="deny" formnovalidate>Deny</button></div></form></body></html>"#,
        html_escape(&client),
        html_escape(&request.client_id),
        html_escape(&request.redirect_uri),
        html_escape(&request.resource),
        html_escape(&request.scope),
        error,
        html_escape(request_id)
    );
    hardened_html(StatusCode::OK, body)
}

pub(super) fn oauth_error_page(status: StatusCode, error: &str, description: &str) -> Response {
    let body = format!(
        r#"<!doctype html><html><head><meta charset="utf-8"><title>dotlink OAuth error</title></head><body><h1>OAuth error</h1><p><strong>{}</strong></p><p>{}</p></body></html>"#,
        html_escape(error),
        html_escape(description)
    );
    hardened_html(status, body)
}

fn hardened_html(status: StatusCode, body: String) -> Response {
    let mut response = (status, Html(body)).into_response();
    let headers = response.headers_mut();
    headers.insert(
        CONTENT_SECURITY_POLICY,
        HeaderValue::from_static(
            "default-src 'none'; style-src 'unsafe-inline'; form-action 'self'; frame-ancestors 'none'",
        ),
    );
    headers.insert(X_FRAME_OPTIONS, HeaderValue::from_static("DENY"));
    headers.insert(REFERRER_POLICY, HeaderValue::from_static("no-referrer"));
    headers.insert(CACHE_CONTROL, HeaderValue::from_static("no-store"));
    headers.insert(X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff"));
    response
}

fn html_escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}
