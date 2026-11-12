use std::{
    collections::HashMap,
    sync::{Arc, RwLock},
    thread,
    time::Duration,
};

use jsonwebtoken::{Algorithm, DecodingKey, Validation, decode, decode_header, get_current_timestamp};
use reqwest::{blocking::Client, header::CACHE_CONTROL};
use serde::Deserialize;

const KEYS_URL: &str =
    "https://www.googleapis.com/service_accounts/v1/jwk/securetoken@system.gserviceaccount.com";
const ISSUER_PREFIX: &str = "https://securetoken.google.com/";
const FETCH_TIMEOUT: Duration = Duration::from_secs(30);
const RETRY_DELAY: Duration = Duration::from_secs(60);

type KeyMap = HashMap<String, DecodingKey>;

#[derive(Debug, Deserialize)]
pub struct Claims {
    pub sub: String,
    pub iat: u64,
}

#[derive(Deserialize)]
struct KeyResponse {
    keys: Vec<Jwk>,
}

#[derive(Deserialize)]
struct Jwk {
    kid: String,
    kty: String,
    n: String,
    e: String,
}

pub struct JwkAuth {
    keys: Arc<RwLock<KeyMap>>,
    validation: Validation,
}

impl JwkAuth {
    pub fn new(project_id: &str) -> JwkAuth {
        let auth = JwkAuth::without_keys(project_id);
        let keys = auth.keys.clone();

        thread::spawn(move || refresh_keys(keys));

        auth
    }

    fn without_keys(project_id: &str) -> JwkAuth {
        let mut validation = Validation::new(Algorithm::RS256);
        validation.set_audience(&[project_id]);
        validation.set_issuer(&[format!("{ISSUER_PREFIX}{project_id}")]);
        validation.set_required_spec_claims(&["exp", "aud", "iss", "sub"]);

        JwkAuth {
            keys: Arc::new(RwLock::new(HashMap::new())),
            validation,
        }
    }

    pub fn verify(&self, token: &str) -> Option<Claims> {
        let kid = decode_header(token).ok()?.kid?;
        let keys = self.keys.read().ok()?;
        let key = keys.get(&kid)?;
        let claims = decode::<Claims>(token, key, &self.validation).ok()?.claims;

        if claims.sub.is_empty() || claims.iat > get_current_timestamp() + self.validation.leeway {
            return None;
        }

        Some(claims)
    }
}

fn refresh_keys(keys: Arc<RwLock<KeyMap>>) {
    loop {
        let delay = match fetch_keys() {
            Ok((fetched, lifetime)) => {
                println!(
                    "Fetched {} Firebase signing keys, next refresh in {}s",
                    fetched.len(),
                    lifetime.as_secs()
                );

                if let Ok(mut current) = keys.write() {
                    *current = fetched;
                }

                lifetime
            }
            Err(e) => {
                eprintln!("Failed to fetch Firebase signing keys: {}", e);
                RETRY_DELAY
            }
        };

        thread::sleep(delay);
    }
}

fn fetch_keys() -> Result<(KeyMap, Duration), String> {
    let client = Client::builder()
        .timeout(FETCH_TIMEOUT)
        .build()
        .map_err(|e| e.to_string())?;

    let response = client
        .get(KEYS_URL)
        .send()
        .and_then(|response| response.error_for_status())
        .map_err(|e| e.to_string())?;

    let lifetime = response
        .headers()
        .get(CACHE_CONTROL)
        .and_then(|value| value.to_str().ok())
        .and_then(parse_max_age)
        .unwrap_or(RETRY_DELAY)
        .max(RETRY_DELAY);
        
    let body = response.text().map_err(|e| e.to_string())?;

    Ok((parse_keys(&body)?, lifetime))
}

fn parse_keys(body: &str) -> Result<KeyMap, String> {
    let response: KeyResponse = serde_json::from_str(body).map_err(|e| e.to_string())?;
    let mut keys = HashMap::new();

    for jwk in response.keys {
        if jwk.kty != "RSA" {
            continue;
        }

        if let Ok(key) = DecodingKey::from_rsa_components(&jwk.n, &jwk.e) {
            keys.insert(jwk.kid, key);
        }
    }

    if keys.is_empty() {
        return Err("response contains no RSA keys".to_string());
    }

    Ok(keys)
}

fn parse_max_age(cache_control: &str) -> Option<Duration> {
    cache_control.split(',').find_map(|directive| {
        let (name, value) = directive.split_once('=')?;

        if !name.trim().eq_ignore_ascii_case("max-age") {
            return None;
        }

        value.trim().parse().ok().map(Duration::from_secs)
    })
}

#[cfg(test)]
mod tests {
    use jsonwebtoken::{EncodingKey, Header, encode};
    use serde_json::{Value, json};

    use super::*;

    const PROJECT_ID: &str = "inkheart-test";
    const KEY_ID: &str = "test-key";
    const MODULUS: &str = "3FfzohCittEKN0uDCjCJYHif6GgiVNUr69TGLROs-hPa6NrINNyPiGIHodMWXFeFb3Xh4-gpwo6mhwnVt7GFSWfQdSeNEqMOHtHbBwGy2_RNin-7rohOC5kQilds8q60GFls7f_Q07YNOmLyGUIql54-ud8FTwu7hllnpmaqIr8EDZ8I4V2dQNos3FMcOjf7ABOc4whfqESZYXRRFWSNEVn8ISwgFp4n0A8eYigAykPFmI5VR3HCk1WCvxwhaLwGYcLvb9sMuROqb3wGmgwGFXvFpw_AojsqVZGmARmvEv1wdMiKlCeTwkIidqvMGNJCGSm45zrBhX9yw5YE37zVzw";
    const PRIVATE_KEY: &[u8] = include_bytes!("../../../test/jwt-test-key.der");

    fn test_auth() -> JwkAuth {
        let auth = JwkAuth::without_keys(PROJECT_ID);
        let body = json!({
            "keys": [{ "kid": KEY_ID, "kty": "RSA", "alg": "RS256", "use": "sig", "n": MODULUS, "e": "AQAB" }]
        });
        *auth.keys.write().unwrap() = parse_keys(&body.to_string()).unwrap();

        auth
    }

    fn valid_claims() -> Value {
        let now = get_current_timestamp();

        json!({
            "aud": PROJECT_ID,
            "iss": format!("{ISSUER_PREFIX}{PROJECT_ID}"),
            "sub": "user-1",
            "iat": now - 10,
            "exp": now + 3600,
        })
    }

    fn claims_with(field: &str, value: Value) -> Value {
        let mut claims = valid_claims();
        claims[field] = value;

        claims
    }

    fn sign(claims: &Value, kid: &str) -> String {
        let mut header = Header::new(Algorithm::RS256);
        header.kid = Some(kid.to_string());

        encode(&header, claims, &EncodingKey::from_rsa_der(PRIVATE_KEY)).unwrap()
    }

    #[test]
    fn accepts_valid_token() {
        let claims = test_auth().verify(&sign(&valid_claims(), KEY_ID));

        assert_eq!(claims.map(|claims| claims.sub), Some("user-1".to_string()));
    }

    #[test]
    fn rejects_wrong_audience() {
        let token = sign(&claims_with("aud", json!("other-project")), KEY_ID);

        assert!(test_auth().verify(&token).is_none());
    }

    #[test]
    fn rejects_wrong_issuer() {
        let token = sign(&claims_with("iss", json!("https://securetoken.google.com/other-project")), KEY_ID);

        assert!(test_auth().verify(&token).is_none());
    }

    #[test]
    fn rejects_expired_token() {
        let token = sign(&claims_with("exp", json!(get_current_timestamp() - 3600)), KEY_ID);

        assert!(test_auth().verify(&token).is_none());
    }

    #[test]
    fn rejects_string_expiry() {
        let token = sign(&claims_with("exp", json!("9999999999")), KEY_ID);

        assert!(test_auth().verify(&token).is_none());
    }

    #[test]
    fn rejects_token_issued_in_future() {
        let token = sign(&claims_with("iat", json!(get_current_timestamp() + 3600)), KEY_ID);

        assert!(test_auth().verify(&token).is_none());
    }

    #[test]
    fn rejects_empty_subject() {
        let token = sign(&claims_with("sub", json!("")), KEY_ID);

        assert!(test_auth().verify(&token).is_none());
    }

    #[test]
    fn rejects_missing_audience() {
        let mut claims = valid_claims();
        claims.as_object_mut().unwrap().remove("aud");

        assert!(test_auth().verify(&sign(&claims, KEY_ID)).is_none());
    }

    #[test]
    fn rejects_unknown_key_id() {
        let token = sign(&valid_claims(), "other-key");

        assert!(test_auth().verify(&token).is_none());
    }

    #[test]
    fn rejects_hmac_token() {
        let mut header = Header::new(Algorithm::HS256);
        header.kid = Some(KEY_ID.to_string());
        let token = encode(&header, &valid_claims(), &EncodingKey::from_secret(MODULUS.as_bytes())).unwrap();

        assert!(test_auth().verify(&token).is_none());
    }

    #[test]
    fn rejects_tokens_before_keys_load() {
        let auth = JwkAuth::without_keys(PROJECT_ID);

        assert!(auth.verify(&sign(&valid_claims(), KEY_ID)).is_none());
    }

    #[test]
    fn rejects_key_set_without_rsa_keys() {
        let body = json!({ "keys": [{ "kid": KEY_ID, "kty": "oct", "n": "", "e": "" }] });

        assert!(parse_keys(&body.to_string()).is_err());
    }

    #[test]
    fn parses_max_age() {
        assert_eq!(
            parse_max_age("public, max-age=19927, must-revalidate, no-transform"),
            Some(Duration::from_secs(19927))
        );
        assert_eq!(parse_max_age("no-cache"), None);
    }
}
