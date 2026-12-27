//! The assistant's hands on two apps the user named: their browser and Spotify.
//!
//! Three rules keep this small enough to trust:
//!
//! - It only opens things and presses media keys. It never reads what is in
//!   either app, signs in, types, or clicks.
//! - A web address loses its query and fragment before it is opened. The model
//!   can be reading text from the web or the screen, and an address is the one
//!   place where such text could carry the conversation out to a stranger's
//!   server. Searches go through the fixed addresses below instead.
//! - Every result says what really happened, so the assistant does not claim a
//!   song is playing when only its search page is open.

use enigo::{Direction, Key, Keyboard};
use serde_json::Value;
use tauri::{AppHandle, Manager, Url};

pub const BROWSER_TOOL: &str = "open_browser";
pub const SPOTIFY_TOOL: &str = "spotify";

/// Longest address opened. Real ones the user would say are far shorter.
const MAX_ADDRESS_CHARS: usize = 200;
/// Longest search, in characters.
const MAX_SEARCH_CHARS: usize = 200;

/// What the model asked the browser to do.
#[derive(Debug, PartialEq)]
enum BrowserRequest {
    Address(String),
    Search(String),
    YouTube(String),
}

/// What the model asked of Spotify.
#[derive(Debug, PartialEq)]
enum SpotifyRequest {
    Open,
    Search(String),
    PlayPause,
    Next,
    Previous,
}

/// A trimmed, single-line, length-limited string field. Missing, empty and
/// wrong-typed values all read as absent.
fn text_field(args: &Value, key: &str) -> Option<String> {
    let text = args.get(key)?.as_str()?;
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let text: String = text.chars().take(MAX_SEARCH_CHARS).collect();
    (!text.is_empty()).then_some(text)
}

fn parse_browser_args(raw: &str) -> Option<BrowserRequest> {
    let args: Value = serde_json::from_str(raw).ok()?;
    if let Some(search) = text_field(&args, "search") {
        let youtube = text_field(&args, "site").is_some_and(|s| s.eq_ignore_ascii_case("youtube"));
        return Some(if youtube {
            BrowserRequest::YouTube(search)
        } else {
            BrowserRequest::Search(search)
        });
    }
    if let Some(address) = text_field(&args, "address") {
        return Some(BrowserRequest::Address(address));
    }
    text_field(&args, "site")
        .filter(|s| s.eq_ignore_ascii_case("youtube"))
        .map(|_| BrowserRequest::Address("youtube.com".to_string()))
}

fn parse_spotify_args(raw: &str) -> Option<SpotifyRequest> {
    let args: Value = serde_json::from_str(raw).ok()?;
    let query = text_field(&args, "query");
    match text_field(&args, "action")?.to_ascii_lowercase().as_str() {
        "search" | "play" => Some(query.map_or(SpotifyRequest::Open, SpotifyRequest::Search)),
        "open" => Some(query.map_or(SpotifyRequest::Open, SpotifyRequest::Search)),
        "play_pause" | "pause" | "resume" => Some(SpotifyRequest::PlayPause),
        "next" => Some(SpotifyRequest::Next),
        "previous" => Some(SpotifyRequest::Previous),
        _ => None,
    }
}

/// The address to open for what the model wrote ("youtube.com",
/// "https://kompas.com/x"), or `None` when it is not an ordinary public web
/// address.
fn safe_address(raw: &str) -> Option<Url> {
    let raw = raw.trim();
    if raw.is_empty() || raw.chars().count() > MAX_ADDRESS_CHARS || raw.contains(' ') {
        return None;
    }
    let with_scheme = if raw.contains("://") {
        raw.to_string()
    } else {
        format!("https://{raw}")
    };
    let mut url = Url::parse(&with_scheme).ok()?;
    if !matches!(url.scheme(), "http" | "https") {
        return None;
    }
    // A name with a dot in it. This leaves out localhost, IPv6 and bare words.
    if !url.domain()?.contains('.') || !url.username().is_empty() || url.password().is_some() {
        return None;
    }
    url.set_query(None);
    url.set_fragment(None);
    Some(url)
}

/// A search page address with the words safely encoded into it.
fn search_address(page: &str, key: &str, words: &str) -> Url {
    let mut url = Url::parse(page).expect("a fixed address");
    url.query_pairs_mut().append_pair(key, words);
    url
}

/// Percent-encode everything but letters and digits, for the last part of a
/// `spotify:search:` address or a path on open.spotify.com.
fn percent_encode(text: &str) -> String {
    text.bytes()
        .map(|b| {
            if b.is_ascii_alphanumeric() {
                (b as char).to_string()
            } else {
                format!("%{b:02X}")
            }
        })
        .collect()
}

/// Where Brave is installed, from the list Windows keeps of apps by file name.
#[cfg(windows)]
fn brave_path() -> Option<std::path::PathBuf> {
    use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE};
    const KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\App Paths\brave.exe";
    [HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE]
        .into_iter()
        .filter_map(|root| {
            let key = winreg::RegKey::predef(root).open_subkey(KEY).ok()?;
            let path: String = key.get_value("").ok()?;
            Some(std::path::PathBuf::from(path.trim_matches('"')))
        })
        .find(|path| path.is_file())
}

#[cfg(not(windows))]
fn brave_path() -> Option<std::path::PathBuf> {
    None
}

/// Whether an app on this PC answers `spotify:` addresses.
#[cfg(windows)]
fn spotify_installed() -> bool {
    winreg::RegKey::predef(winreg::enums::HKEY_CLASSES_ROOT)
        .open_subkey("spotify")
        .is_ok()
}

#[cfg(not(windows))]
fn spotify_installed() -> bool {
    false
}

/// Open a web address in Brave, or in the default browser when Brave is not
/// installed. Returns the browser's name for the reply.
fn open_web(url: &Url) -> Result<&'static str, String> {
    if let Some(brave) = brave_path() {
        // One argument, never a command line, and always starting with "http",
        // so nothing in it can be read as a switch.
        match std::process::Command::new(brave).arg(url.as_str()).spawn() {
            Ok(_) => return Ok("Brave"),
            Err(e) => log::warn!("Brave would not start, using the default browser: {e}"),
        }
    }
    tauri_plugin_opener::open_url(url.as_str(), None::<&str>)
        .map(|_| "the browser")
        .map_err(|e| e.to_string())
}

/// Run `open_browser` and say what happened, for the model to relay.
pub fn run_browser(arguments: &str) -> String {
    let (url, what) = match parse_browser_args(arguments) {
        Some(BrowserRequest::Address(raw)) => match safe_address(&raw) {
            Some(url) => {
                let what = url.domain().unwrap_or_default().to_string();
                (url, what)
            }
            None => {
                return "Nothing was opened: that is not a normal web address. Ask the user which \
                        site they mean, or search for it instead."
                    .to_string()
            }
        },
        Some(BrowserRequest::Search(words)) => (
            search_address("https://search.brave.com/search", "q", &words),
            format!("a web search for \"{words}\""),
        ),
        Some(BrowserRequest::YouTube(words)) => (
            search_address("https://www.youtube.com/results", "search_query", &words),
            format!("a YouTube search for \"{words}\""),
        ),
        None => return "Nothing was opened: say an address or what to search for.".to_string(),
    };
    match open_web(&url) {
        Ok(browser) => format!(
            "Opened {what} in {browser}. You cannot see the page. Tell the user it is open, in one \
             short sentence."
        ),
        Err(e) => format!("Nothing was opened: {e}"),
    }
}

/// Run `spotify` and say what happened, for the model to relay.
pub fn run_spotify(app: &AppHandle, arguments: &str) -> String {
    match parse_spotify_args(arguments) {
        Some(SpotifyRequest::Open) => match open_spotify(None) {
            Ok(()) => "Spotify is open. Tell the user in one short sentence.".to_string(),
            Err(e) => format!("Spotify was not opened: {e}"),
        },
        Some(SpotifyRequest::Search(words)) => match open_spotify(Some(&words)) {
            Ok(()) => format!(
                "Spotify is open on the search results for \"{words}\". Nothing is playing yet: \
                 you cannot start a particular song. Tell the user to press play on the one they \
                 want, in one short sentence."
            ),
            Err(e) => format!("Spotify was not opened: {e}"),
        },
        Some(SpotifyRequest::PlayPause) => {
            press(app, Key::MediaPlayPause, "The play/pause key was pressed")
        }
        Some(SpotifyRequest::Next) => press(app, Key::MediaNextTrack, "The next key was pressed"),
        Some(SpotifyRequest::Previous) => {
            press(app, Key::MediaPrevTrack, "The previous key was pressed")
        }
        None => "Nothing was done: use open, search, play_pause, next or previous.".to_string(),
    }
}

/// Open the Spotify app, on a search when given one. Without the app, its web
/// player opens in the browser.
fn open_spotify(search: Option<&str>) -> Result<(), String> {
    let words = search.map(percent_encode);
    if spotify_installed() {
        let address = match &words {
            Some(words) => format!("spotify:search:{words}"),
            None => "spotify:".to_string(),
        };
        return tauri_plugin_opener::open_url(address, None::<&str>).map_err(|e| e.to_string());
    }
    let address = match &words {
        Some(words) => format!("https://open.spotify.com/search/{words}"),
        None => "https://open.spotify.com/".to_string(),
    };
    open_web(&Url::parse(&address).map_err(|e| e.to_string())?).map(|_| ())
}

/// Press one of the keyboard's media keys. Windows sends it to whichever app
/// played last, which is why the result says "key pressed" and not "paused".
fn press(app: &AppHandle, key: Key, done: &str) -> String {
    let Some(state) = app.try_state::<crate::input::EnigoState>() else {
        return "Nothing was pressed: the keyboard is not available yet.".to_string();
    };
    let Ok(mut enigo) = state.0.lock() else {
        return "Nothing was pressed: the keyboard is busy.".to_string();
    };
    match enigo.key(key, Direction::Click) {
        Ok(()) => format!("{done}. It goes to whatever played last. Confirm in a few words."),
        Err(e) => format!("Nothing was pressed: {e}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addresses_are_opened_without_their_query() {
        let open = |raw: &str| safe_address(raw).map(|u| u.to_string());
        assert_eq!(open("youtube.com").as_deref(), Some("https://youtube.com/"));
        assert_eq!(
            open("https://kompas.com/bola?leak=secret#x").as_deref(),
            Some("https://kompas.com/bola")
        );
    }

    #[test]
    fn only_ordinary_web_addresses_are_opened() {
        for raw in [
            "",
            "youtube",
            "localhost:3000",
            "http://127.0.0.1/",
            "http://[::1]/",
            "file:///C:/Windows",
            "javascript:alert(1)",
            "ms-settings:privacy",
            "https://me:pw@example.com",
            "two words.com",
        ] {
            assert!(safe_address(raw).is_none(), "{raw:?}");
        }
        assert!(safe_address(&format!("a.com/{}", "x".repeat(300))).is_none());
    }

    #[test]
    fn searches_are_encoded_into_the_address() {
        let url = search_address("https://search.brave.com/search", "q", "a&b=c resep soto");
        assert_eq!(
            url.as_str(),
            "https://search.brave.com/search?q=a%26b%3Dc+resep+soto"
        );
        assert_eq!(
            percent_encode("Hindia: \"Evaluasi\""),
            "Hindia%3A%20%22Evaluasi%22"
        );
    }

    #[test]
    fn arguments_are_read_in_the_shapes_models_send() {
        assert_eq!(
            parse_browser_args(r#"{"search":" lagu  baru ","site":"YouTube"}"#),
            Some(BrowserRequest::YouTube("lagu baru".into()))
        );
        assert_eq!(
            parse_browser_args(r#"{"site":"youtube"}"#),
            Some(BrowserRequest::Address("youtube.com".into()))
        );
        assert_eq!(parse_browser_args(r#"{"address":5}"#), None);
        assert_eq!(
            parse_spotify_args(r#"{"action":"play","query":"Hindia"}"#),
            Some(SpotifyRequest::Search("Hindia".into()))
        );
        assert_eq!(
            parse_spotify_args(r#"{"action":"pause"}"#),
            Some(SpotifyRequest::PlayPause)
        );
        assert_eq!(parse_spotify_args("{broken"), None);
    }
}
