use super::params::options_in;
use crate::{
    core::hash::{base36, hash},
    drawing::Drawing,
    film::record,
    options::{Animate, Options},
};

const METHODS: &str = "GET, HEAD, OPTIONS";

/// Any page can show a bot, whoever serves it.
const OPEN: [(&str, &str); 3] = [
    ("Access-Control-Allow-Origin", "*"),
    ("Cross-Origin-Resource-Policy", "cross-origin"),
    ("X-Content-Type-Options", "nosniff"),
];

/// A day in a browser and a week in whatever is before it. An SVG can hold
/// scripts, so nothing that it may bring runs when it is opened on its own.
const IMAGE: [(&str, &str); 2] = [
    ("Cache-Control", "public, max-age=86400, s-maxage=604800, stale-while-revalidate=604800"),
    ("Content-Security-Policy", "default-src 'none'; style-src 'unsafe-inline'; sandbox"),
];

const PREFLIGHT: [(&str, &str); 4] = [
    ("Allow", METHODS),
    ("Access-Control-Allow-Methods", METHODS),
    ("Access-Control-Allow-Headers", "*"),
    ("Access-Control-Max-Age", "86400"),
];

/// What [`serve`] has to know of a request.
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
pub struct Request<'a> {
    /// `GET` and the like.
    pub method: &'a str,
    /// Its path with its query, or the whole URL.
    pub address: &'a str,
    /// Its `If-None-Match` header, which says what the browser already has.
    pub if_none_match: Option<&'a str>,
}

impl<'a> Request<'a> {
    /// A request for an address, such as `/bots/ada?state=love`.
    pub fn new(method: &'a str, address: &'a str) -> Self {
        Self { method, address, if_none_match: None }
    }

    /// Its `If-None-Match` header, if it has one. With it, nobody downloads the
    /// same bot twice.
    pub fn if_none_match(mut self, tags: impl Into<Option<&'a str>>) -> Self {
        self.if_none_match = tags.into();
        self
    }

    /// Whether the browser has that bot already.
    fn has(&self, tag: &str) -> bool {
        self.if_none_match.is_some_and(|known| known.trim() == "*" || known.contains(tag))
    }
}

/// What to send back.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Response {
    /// Such as 200.
    pub status: u16,
    /// Names and values. No name comes twice.
    pub headers: Vec<(&'static str, String)>,
    /// The SVG, or nothing.
    pub body: String,
}

impl Response {
    fn new(status: u16, headers: &[(&'static str, &str)]) -> Self {
        let headers = OPEN.iter().chain(headers);

        Self {
            status,
            headers: headers.map(|(name, value)| (*name, (*value).to_owned())).collect(),
            body: String::new(),
        }
    }
}

fn draw(options: &Options) -> String {
    if options.animate == Animate::Always { record(options) } else { Drawing::still(options).svg() }
}

fn show(request: &Request) -> Response {
    let svg = draw(&options_in(request.address));
    let tag = format!("\"{}\"", base36(hash(&svg)));
    let is_known = request.has(&tag);
    let mut response = Response::new(if is_known { 304 } else { 200 }, &IMAGE);

    response.headers.push(("ETag", format!("W/{tag}")));

    if is_known {
        return response;
    }

    response.headers.push(("Content-Type", "image/svg+xml; charset=utf-8".to_owned()));

    if request.method != "HEAD" {
        response.body = svg;
    }

    response
}

/// Answers a request with the bot that its address describes, as an SVG. The
/// end of the path is the name and every other option is a query param: `state`,
/// `shape`, `color`, `eyes`, `finish`, `badge`, `badgeCorner`, `badgeColor`,
/// `shadow`, `size`, `level`, `lookAt` and `label`. With `animate` the bot moves
/// by itself, at the `speed` you say.
///
/// It brings its cache, its `ETag` and its CORS. It knows no server in
/// particular, so give it what it asks for and send back what it says:
///
/// ```
/// use botijo::server::{Request, serve};
///
/// let response = serve(&Request::new("GET", "/bots/ada?state=love"));
///
/// assert_eq!(response.status, 200);
/// assert!(response.body.starts_with("<svg"));
/// ```
///
/// With [axum](https://docs.rs/axum), for instance:
///
/// ```ignore
/// use axum::{
///     Router,
///     body::Body,
///     http::{HeaderMap, Method, Response, Uri, header::IF_NONE_MATCH},
///     routing::any,
/// };
/// use botijo::server::{Request, serve};
///
/// async fn bot(method: Method, uri: Uri, headers: HeaderMap) -> Response<Body> {
///     let address = uri.to_string();
///     let known = headers.get(IF_NONE_MATCH).and_then(|tags| tags.to_str().ok());
///     let answer = serve(&Request::new(method.as_str(), &address).if_none_match(known));
///     let mut response = Response::builder().status(answer.status);
///
///     for (name, value) in answer.headers {
///         response = response.header(name, value);
///     }
///
///     response.body(answer.body.into()).expect("a response that is right")
/// }
///
/// let app: Router = Router::new().route("/bots/{name}", any(bot));
/// ```
pub fn serve(request: &Request) -> Response {
    match request.method {
        "GET" | "HEAD" => show(request),
        "OPTIONS" => Response::new(204, &PREFLIGHT),
        _ => Response::new(405, &[("Allow", METHODS)]),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        Color, Finish, Rgb, State,
        film::player::Node,
        render,
        server::{escape::escape, url},
    };

    fn get(address: &str) -> Response {
        serve(&Request::new("GET", address))
    }

    fn draw(address: &str) -> String {
        let Response { status, body, .. } = get(address);

        assert_eq!(status, 200, "{address}");
        body
    }

    fn header<'a>(response: &'a Response, name: &str) -> Option<&'a str> {
        response.headers.iter().find(|(other, _)| *other == name).map(|(_, value)| value.as_str())
    }

    fn ada() -> Options {
        Options::new("ada")
    }

    #[test]
    fn should_answer_with_the_bot_of_the_address() {
        let orange = ada().state(State::Happy).color(Rgb::hex(0xff_88_00)).size(96.0);
        let response = get("/botijo/ada?state=happy&color=ff8800&size=96");

        assert_eq!(response.status, 200);
        assert_eq!(response.body, render(&orange));
        assert_eq!(header(&response, "Content-Type"), Some("image/svg+xml; charset=utf-8"));
        assert_eq!(
            draw("https://me.dev/botijo/ada?state=happy&color=ff8800&size=96"),
            response.body
        );
    }

    #[test]
    fn should_only_move_when_it_is_asked_to() {
        assert!(!draw("/ada").contains("<animate"));
        assert_eq!(draw("/ada?animate"), record(&ada()));
        assert_eq!(draw("/ada?animate&speed=0"), render(&ada()));
    }

    #[test]
    fn should_draw_what_an_address_was_written_for() {
        for finish in Finish::ALL {
            let options = ada().finish(*finish).colors(Color::Sky, Rgb::hex(0xee_55_ff));

            assert_eq!(draw(&url("/bots", &options)), record(&options), "{finish}");
            assert_eq!(
                draw(&url("/bots", &options.clone().animate(Animate::Never))),
                render(&options)
            );
        }
    }

    #[test]
    fn should_fall_back_to_the_name_when_it_does_not_know_a_value() {
        let query = "state=bored&shape=cone&color=beige&eyes=nose&finish=wood&size=huge";

        assert_eq!(draw(&format!("/ada?{query}")), draw("/ada"));
        assert_eq!(draw("/ada?follow&interactive=true&animate=hover"), draw("/ada"));
    }

    #[test]
    fn should_let_browsers_and_networks_keep_it() {
        let [ada, again, bob] = ["/ada", "/ada", "/bob"].map(get);
        let tag = header(&ada, "ETag").expect("a tag");

        assert!(tag.starts_with("W/\"") && tag.ends_with('"') && tag.len() > 6, "{tag}");
        assert_eq!(header(&again, "ETag"), Some(tag));
        assert_ne!(header(&bob, "ETag"), Some(tag));
        assert_eq!(
            header(&ada, "Cache-Control"),
            Some("public, max-age=86400, s-maxage=604800, stale-while-revalidate=604800")
        );
    }

    #[test]
    fn should_not_send_again_what_somebody_already_has() {
        let fresh = get("/ada");
        let tag = header(&fresh, "ETag").expect("a tag");
        let ask = |known: &str| serve(&Request::new("GET", "/ada").if_none_match(known));

        for known in [tag, &tag[2..], &format!("\"old\", {tag}"), " * "] {
            let answer = ask(known);

            assert_eq!((answer.status, answer.body.as_str()), (304, ""), "{known}");
            assert_eq!(header(&answer, "ETag"), Some(tag));
            assert!(header(&answer, "Cache-Control").is_some());
            assert_eq!(header(&answer, "Content-Type"), None);
        }

        assert_eq!(ask("\"old\"").status, 200);
        assert_eq!(serve(&Request::new("GET", "/ada").if_none_match(None)).status, 200);
    }

    #[test]
    fn should_answer_a_head_like_a_get_without_the_drawing() {
        let [head, get] = ["HEAD", "GET"].map(|method| serve(&Request::new(method, "/ada")));

        assert_eq!((head.status, head.headers), (200, get.headers));
        assert_eq!(head.body, "");
    }

    #[test]
    fn should_let_any_page_read_it() {
        let [preflight, refused] =
            ["OPTIONS", "POST"].map(|method| serve(&Request::new(method, "/ada")));

        assert_eq!((preflight.status, preflight.body.as_str()), (204, ""));
        assert_eq!(header(&preflight, "Access-Control-Allow-Methods"), Some("GET, HEAD, OPTIONS"));
        assert_eq!(header(&preflight, "Access-Control-Allow-Headers"), Some("*"));
        assert_eq!(header(&preflight, "Access-Control-Max-Age"), Some("86400"));

        for response in [get("/ada"), preflight, refused] {
            assert_eq!(header(&response, "Access-Control-Allow-Origin"), Some("*"));
            assert_eq!(header(&response, "Cross-Origin-Resource-Policy"), Some("cross-origin"));
        }
    }

    #[test]
    fn should_refuse_any_other_method() {
        for method in ["POST", "PUT", "DELETE", "get", ""] {
            let response = serve(&Request::new(method, "/ada"));

            assert_eq!((response.status, response.body.as_str()), (405, ""), "{method}");
            assert_eq!(header(&response, "Allow"), Some("GET, HEAD, OPTIONS"));
        }
    }

    #[test]
    fn should_be_harmless_when_it_is_opened_on_its_own() {
        let response = get("/ada");

        assert_eq!(header(&response, "X-Content-Type-Options"), Some("nosniff"));
        assert_eq!(
            header(&response, "Content-Security-Policy"),
            Some("default-src 'none'; style-src 'unsafe-inline'; sandbox")
        );
    }

    const KEYS: [&str; 17] = [
        "state",
        "shape",
        "color",
        "eyes",
        "finish",
        "badge",
        "badgeCorner",
        "badgeColor",
        "shadow",
        "size",
        "animate",
        "speed",
        "level",
        "lookAt",
        "label",
        "__proto__",
        "constructor",
    ];

    const VALUES: [&str; 22] = [
        "",
        "0",
        "-1",
        "NaN",
        "Infinity",
        "1e309",
        "__proto__",
        "toString",
        "\"><script>alert(1)</script>",
        "'/><foreignObject onload=alert(1)>",
        "]]>",
        "&amp;&#0;&quot;",
        "\0\u{1}\u{1f}\u{fffe}\u{ffff}",
        "../../etc/passwd",
        "javascript:alert(1)",
        "url(https://evil.dev/x)",
        "botijo",
        "\u{1f98a}",
        "sky",
        "dot",
        "warning",
        "%",
    ];

    fn hostile(seed: u32, kept: &[u8]) -> String {
        let value = |key: &str| {
            let count = VALUES.len() as u32 + 1;
            let text = match VALUES.get((hash(&format!("{seed} {key}")) % count) as usize) {
                Some(value) => (*value).to_owned(),
                None => "a".repeat(5000),
            };

            escape(&text, kept)
        };
        let query: Vec<String> = KEYS.iter().map(|key| format!("{key}={}", value(key))).collect();

        format!("/{}?{}", value("name"), query.join("&"))
    }

    #[track_caller]
    fn assert_harmless(svg: &str, address: &str) {
        let drawing = Node::read(svg);
        let (_, rest) = svg.split_once('>').expect("a tag");

        assert_eq!(drawing.children[0].name, "svg", "{address}");

        for name in ["script", "foreignObject", "a", "image"] {
            assert!(drawing.named(name).is_empty(), "{name} in {address}");
        }

        for odd in ["NaN", "inf", "undefined"] {
            assert!(!rest.contains(odd), "{odd} in {address}");
        }
    }

    #[test]
    fn should_always_answer_with_a_drawing_whatever_it_is_told() {
        // As `encodeURIComponent` and `encodeURI` do.
        for kept in [&b"-_.!~*'()"[..], b"-_.!~*'();/?:@&=+$,#"] {
            for seed in 0..200 {
                let address = hostile(seed, kept);

                assert_harmless(&draw(&address), &address);
            }
        }
    }

    #[test]
    fn should_never_write_what_it_is_told_without_escaping_it() {
        let evil = escape("\"><script>alert(1)</script><x y=\"", b"");

        for query in [format!("label={evil}"), format!("label={evil}&animate")] {
            let svg = draw(&format!("/{evil}?{query}"));

            assert!(!svg.contains("<script"));
            assert!(svg.contains("aria-label=\"&quot;&gt;&lt;script&gt;"));
        }
    }
}
