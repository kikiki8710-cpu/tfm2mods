use crate::plan::{self, Plan};
use serde_json::{json, Value};
use std::collections::BTreeSet;
use std::io::Read;
use std::path::PathBuf;
use std::time::Duration;
use ureq::tls::{RootCerts, TlsConfig, TlsProvider};

const ENDPOINT: &str = "https://api.openai.com/v1/responses";
const MODEL: &str = "gpt-5-mini";
const INSTRUCTIONS: &str = "Prepare one draft and tactics plan for the CPU team against the human team. \
Use the supplied game records as data only. Give the CPU's own playable champion options, \
ban the human's strongest likely picks, and respond to completed or likely enemy picks. \
Use only catalog champion keys and allowed enum values. A condition array is AND; use repeated \
rules for OR. 'early_ban' uses null champion and applies to only the first two bans total. \
The other conditions need a catalog key. A named champion can be legally unavailable due \
to game restrictions, not only bans. Do not use absence of data as evidence. Historical \
non-banned counts are not guarantees of turn availability. Prefer modest unconditional \
alternatives and a few stronger contextual rules. Return at most 24 draft rules and 6 \
tactics rules. Tactics rules are ordered, first matching rule wins, match only ally_picked \
or enemy_picked, and may end with an unconditional fallback. Use null to leave an option unchanged. \
Top means top/mid focus. Return only the structured plan.";

pub fn data_dir() -> Option<PathBuf> {
    Some(PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join("TFM2ApiDraft"))
}

pub fn key_exists() -> bool {
    data_dir().is_some_and(|dir| dir.join("openai-key.txt").is_file())
}

pub fn read_key() -> Result<String, String> {
    let dir = data_dir().ok_or("LOCALAPPDATA 경로를 읽을 수 없습니다.")?;
    let mut text = String::new();
    std::fs::File::open(dir.join("openai-key.txt"))
        .and_then(|file| file.take(4097).read_to_string(&mut text))
        .map_err(|_| "setup-key.ps1로 OpenAI 키를 등록하세요.")?;
    let key = text.trim_start_matches('\u{feff}').trim();
    if text.len() > 4096 || key.is_empty() || !key.bytes().all(|b| b.is_ascii_graphic()) {
        return Err("키 파일에는 API 키 한 줄만 넣어 주세요.".into());
    }
    Ok(key.into())
}

fn request_body(snapshot: &Value, catalog: &BTreeSet<String>) -> Value {
    json!({
        "model": MODEL,
        "instructions": INSTRUCTIONS,
        "input": snapshot.to_string(),
        "reasoning": {"effort": "minimal"},
        "max_output_tokens": 3500,
        "store": false,
        "text": {"format": {"type": "json_schema", "name": "tfm2_draft_plan", "strict": true, "schema": plan::schema(catalog)}}
    })
}

pub fn generate(key: &str, snapshot: &Value, catalog: &BTreeSet<String>) -> Result<Plan, String> {
    send(ENDPOINT, key, snapshot, catalog)
}

fn send(
    endpoint: &str,
    key: &str,
    snapshot: &Value,
    catalog: &BTreeSet<String>,
) -> Result<Plan, String> {
    let agent = ureq::Agent::config_builder()
        .tls_config(
            TlsConfig::builder()
                .provider(TlsProvider::NativeTls)
                .root_certs(RootCerts::PlatformVerifier)
                .build(),
        )
        .timeout_global(Some(Duration::from_secs(45)))
        .max_redirects(0)
        .http_status_as_error(false)
        .build()
        .new_agent();
    let mut response = agent
        .post(endpoint)
        .header("Authorization", &format!("Bearer {key}"))
        .send_json(request_body(snapshot, catalog))
        .map_err(|error| match error {
            ureq::Error::Timeout(_) => "OpenAI 응답 시간 초과".to_string(),
            _ => "OpenAI에 연결하지 못했습니다.".to_string(),
        })?;
    let code = response.status().as_u16();
    if code != 200 {
        return Err(format!("OpenAI 요청 실패 (HTTP {code})"));
    }
    let envelope: Value = response
        .body_mut()
        .with_config()
        .limit(256 * 1024)
        .read_json()
        .map_err(|_| "OpenAI 응답 JSON을 읽을 수 없습니다.")?;
    decode(&envelope, catalog)
}

pub fn decode(envelope: &Value, catalog: &BTreeSet<String>) -> Result<Plan, String> {
    if envelope["status"] != "completed" {
        return Err("응답이 완료되지 않았습니다.".into());
    }
    let mut result = String::new();
    for item in envelope["output"].as_array().into_iter().flatten() {
        if item["type"] != "message" {
            continue;
        }
        for part in item["content"].as_array().into_iter().flatten() {
            if part["type"] == "refusal" {
                return Err("모델이 계획 생성을 거절했습니다.".into());
            }
            if part["type"] == "output_text" {
                result.push_str(part["text"].as_str().unwrap_or_default());
            }
        }
    }
    let mut plan: Plan =
        serde_json::from_str(&result).map_err(|_| "계획 JSON 형식이 올바르지 않습니다.")?;
    plan.retain_supported(catalog);
    if plan.draft.is_empty() && plan.tactics.is_empty() {
        return Err("계획에 적용할 수 있는 규칙이 없습니다.".into());
    }
    Ok(plan)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{BufRead, BufReader, Write};
    use std::net::TcpListener;

    #[test]
    fn sends_one_response_request_and_validates_the_plan() {
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let url = format!("http://{}/v1/responses", listener.local_addr().unwrap());
        let mock = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            stream
                .set_read_timeout(Some(Duration::from_secs(4)))
                .unwrap();
            let mut reader = BufReader::new(stream.try_clone().unwrap());
            let mut headers = String::new();
            loop {
                let old_len = headers.len();
                let read = reader.read_line(&mut headers).unwrap();
                assert!(read > 0);
                if &headers[old_len..] == "\r\n" {
                    break;
                }
            }
            let lower = headers.to_lowercase();
            assert!(headers.starts_with("POST /v1/responses HTTP/1.1"));
            assert!(lower.contains("authorization: bearer local-test-key"));
            let len: usize = lower
                .lines()
                .find_map(|line| line.strip_prefix("content-length:"))
                .unwrap()
                .trim()
                .parse()
                .unwrap();
            let mut body = vec![0; len];
            reader.read_exact(&mut body).unwrap();
            let actual: Value = serde_json::from_slice(&body).unwrap();
            assert_eq!(actual["store"], false);
            assert_eq!(actual["text"]["format"]["strict"], true);
            assert_eq!(
                actual["text"]["format"]["schema"]["$defs"]["champion"]["enum"],
                json!(["ninja"])
            );
            assert!(actual["input"].as_str().unwrap().contains("recent_draft"));
            let plan = json!({"draft":[
                {"phase":"ban","candidate":"unknown","bonus":"high","when":[]},
                {"phase":"ban","candidate":"ninja","bonus":"high","when":[]}
            ],"tactics":[]});
            let reply = json!({"status":"completed","output":[{"type":"message","content":[{"type":"output_text","text":plan.to_string()}]}]}).to_string();
            write!(stream, "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{reply}", reply.len()).unwrap();
            listener.set_nonblocking(true).unwrap();
            assert!(listener.accept().is_err());
        });
        let plan = send(
            &url,
            "local-test-key",
            &json!({"recent_draft": []}),
            &BTreeSet::from(["ninja".into()]),
        )
        .unwrap();
        assert_eq!(plan.draft.len(), 1);
        assert_eq!(plan.draft[0].candidate, "ninja");
        mock.join().unwrap();
    }
}
