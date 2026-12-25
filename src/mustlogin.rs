// MUST_LOGIN / JWT support for hbbs (ported from lejianwen/rustdesk-server fork)
use once_cell::sync::Lazy;
use std::env;
use std::sync::atomic::{AtomicBool, Ordering};

pub static MUST_LOGIN: AtomicBool = AtomicBool::new(false);

/// JWT secret (env MUST_LOGIN_JWT_KEY or RUSTDESK_API_JWT_KEY)
pub static SECRET: Lazy<String> = Lazy::new(|| {
    env::var("RUSTDESK_API_JWT_KEY")
        .or_else(|_| env::var("MUST_LOGIN_JWT_KEY"))
        .unwrap_or_default()
});

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct Claims {
    pub user_id: u32,
    pub exp: usize,
}

/// Verify a JWT token (HS256). Returns true when valid or when no secret is configured.
pub fn verify_token(token: &str) -> bool {
    if SECRET.is_empty() {
        // 没有配置 secret 时不校验签名，只要有 token 即放行
        return !token.is_empty();
    }
    use jsonwebtoken::{decode, DecodingKey, Validation};
    match decode::<Claims>(
        token,
        &DecodingKey::from_secret(SECRET.as_bytes()),
        &Validation::new(jsonwebtoken::Algorithm::HS256),
    ) {
        Ok(data) => {
            let now = chrono::Utc::now().timestamp() as usize;
            data.claims.exp > now
        }
        Err(_) => false,
    }
}

/// 解析 --must-login / MUST_LOGIN 环境变量，决定是否强制登录
pub fn init_must_login(arg: Option<String>) {
    let val = arg.unwrap_or_default();
    if val.eq_ignore_ascii_case("y")
        || val.eq_ignore_ascii_case("true")
        || (val.is_empty()
            && std::env::var("MUST_LOGIN")
                .map(|v| v.eq_ignore_ascii_case("y") || v.eq_ignore_ascii_case("true") || v == "1")
                .unwrap_or(false))
    {
        MUST_LOGIN.store(true, Ordering::SeqCst);
    }
    hbb_common::log::info!(
        "MUST_LOGIN={}, JWT_SECRET configured={}",
        MUST_LOGIN.load(Ordering::SeqCst),
        !SECRET.is_empty()
    );
}
