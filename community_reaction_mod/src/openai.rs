use serde_json::{json, Value};
use std::io::Read;
use std::path::PathBuf;
use std::time::Duration;
use ureq::tls::{RootCerts, TlsConfig, TlsProvider};

pub const MODEL: &str = "gpt-5-mini";
const MAX_KEY_BYTES: u64 = 4096;
const REQUEST_TIMEOUT: Duration = Duration::from_secs(240);
const GALLERY_VOICE: &str = r#"가상의 게임 팬 게시판에 올라오는 한국어 글·댓글의 말투를 정한다. 주어진 경기 기록, 등장인물, 출력 형식은 그대로 따른다.
- 제목과 댓글부터 짧게 쳐라. 주어를 생략한 반말, 툭 끊긴 문장, 헛웃음, 비꼼, 서로 물고 늘어지는 대꾸를 섞어라. 기사 제목이나 정중한 경기 요약처럼 쓰지 마라.
- 한 묶음에서 대략 절반 이상은 거친 반응으로 쓴다. 빡침, 황당함, 감탄이 어울리는 곳에서는 씨발, 좆같다, 존나, 개지랄 같은 욕을 실제 문장에 넣어라. 줄임말과 풀어 쓴 욕을 섞고, 제목에만 몰거나 모든 문장을 같은 욕으로 시작하지 마라.
- 말맛 예시: “와 씨발 저 한타를 그렇게 갖다 바치네ㅋㅋ”, “딜표 좀 봐라. 저걸 정글 탓을 하네”, “밴픽 개같이 했는데 저걸 비빈 게 더 웃김”. 예시는 말투만 참고하고, 실제 경기 장면에 맞는 다른 표현을 써라.
- 욕 섞인 칭찬, 짧은 비꼼, 차분한 반박도 섞어 게시글마다 말하는 사람이 다르게 느껴지게 해라. 욕은 경기 내용, 밴픽, 운영, 플레이에 겨냥한다. 패드립과 집단 혐오 표현은 제외한다."#;

fn key_path() -> Option<PathBuf> {
    if let Some(path) = std::env::var_os("TFM2_COMMUNITY_KEY_FILE") {
        return Some(path.into());
    }
    Some(PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join("TFM2Community/openai-key.txt"))
}

fn read_key() -> Result<String, String> {
    const MISSING: &str =
        "OpenAI 키를 %LOCALAPPDATA%\\TFM2Community\\openai-key.txt에 한 줄로 저장하세요.";
    let path = key_path().ok_or(MISSING)?;
    let mut text = String::new();
    std::fs::File::open(path)
        .and_then(|file| file.take(MAX_KEY_BYTES + 1).read_to_string(&mut text))
        .map_err(|_| MISSING)?;
    let key = text.trim_start_matches('\u{feff}').trim();
    if key.is_empty() {
        return Err(MISSING.into());
    }
    if text.len() as u64 > MAX_KEY_BYTES || !key.bytes().all(|b| b.is_ascii_graphic()) {
        return Err("OpenAI 키 파일에는 키 한 줄만 저장하세요.".into());
    }
    Ok(key.into())
}

pub fn generate(prompt: &str, max_tokens: u64, gallery_voice: bool) -> Result<String, String> {
    let key = read_key()?;
    let agent = ureq::Agent::config_builder()
        .tls_config(
            TlsConfig::builder()
                .provider(TlsProvider::NativeTls)
                .root_certs(RootCerts::PlatformVerifier)
                .build(),
        )
        .timeout_global(Some(REQUEST_TIMEOUT))
        .max_redirects(0)
        .http_status_as_error(false)
        .build()
        .new_agent();
    let mut request = json!({
        "model": MODEL,
        "input": prompt,
        "max_output_tokens": max_tokens.clamp(256, 12000),
        "reasoning": { "effort": "minimal" },
        "store": false,
    });
    if gallery_voice {
        request["instructions"] = Value::String(GALLERY_VOICE.into());
    }
    let mut response = agent
        .post("https://api.openai.com/v1/responses")
        .header("Authorization", &format!("Bearer {key}"))
        .send_json(request)
        .map_err(|error| match error {
            ureq::Error::Timeout(_) => "OpenAI 응답 시간이 초과됐습니다. 다시 시도해 주세요.",
            _ => "OpenAI에 연결할 수 없습니다. 네트워크를 확인하고 다시 시도하세요.",
        })?;
    match response.status().as_u16() {
        200 => {}
        401 => return Err("OpenAI 키가 유효하지 않습니다. 키 파일을 확인하세요.".into()),
        403 | 404 => {
            return Err(format!(
                "OpenAI 키에 {MODEL} 모델을 호출할 권한이 있는지 확인하세요."
            ))
        }
        429 => return Err("RATE_LIMIT: OpenAI API 사용량 한도나 결제를 확인하세요.".into()),
        code => return Err(format!("OpenAI API 요청 실패 (HTTP {code}).")),
    }
    let body: Value = response
        .body_mut()
        .with_config()
        .limit(2 * 1024 * 1024)
        .read_json()
        .map_err(|_| "OpenAI 응답을 읽을 수 없습니다.")?;
    let text = body["output"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|item| item["type"] == "message")
        .filter_map(|item| item["content"].as_array())
        .flatten()
        .filter(|part| part["type"] == "output_text")
        .filter_map(|part| part["text"].as_str())
        .collect::<Vec<_>>()
        .join("\n");
    if text.trim().is_empty() {
        return Err("OpenAI 응답에 표시할 텍스트가 없습니다.".into());
    }
    Ok(text)
}
