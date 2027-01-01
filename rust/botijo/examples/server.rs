//! Serves bots from their address, with nothing but the standard library.
//!
//! ```sh
//! cargo run --release --example server
//! cargo run --release --example server -- 127.0.0.1:9000
//! ```
//!
//! The page at `/` has a few of them. Any other is at `/bots/<name>`.

use std::{
    env,
    io::{self, BufRead, BufReader, Read, Write},
    net::{TcpListener, TcpStream},
    thread,
    time::Duration,
};

use botijo::{
    Animate, Badge, Finish, Options, Shape, State,
    server::{Request, serve, url},
};

const ADDRESS: &str = "127.0.0.1:8787";
const BOTS: &str = "/bots";
/// Nobody needs to send more than this before the drawing.
const LONGEST: u64 = 16 * 1024;
const PATIENCE: Duration = Duration::from_secs(5);
/// How long to wait before letting somebody else in, when somebody could not.
const PAUSE: Duration = Duration::from_millis(50);

const TOP: &str = r#"<!doctype html>
<html lang="en">
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Bots from an address</title>
<style>
  :root { color-scheme: light dark; font: 16px/1.5 system-ui, sans-serif; }
  body { max-width: 56rem; margin: 4rem auto; padding: 0 1.5rem; }
  h1 { margin: 0; font-size: 1.75rem; }
  h2 { margin: 3.5rem 0 1.5rem; font-size: 1.125rem; }
  p { margin: .5rem 0; max-width: 40rem; }
  ul { display: grid; grid-template-columns: repeat(auto-fill, minmax(9rem, 1fr)); gap: 2.5rem 1.5rem; margin: 0; padding: 0; list-style: none; }
  img { display: block; width: 6rem; height: 6rem; margin-bottom: .75rem; }
  a { color: inherit; font: .8125rem/1.4 ui-monospace, monospace; overflow-wrap: anywhere; }
</style>
<h1>Bots from an address</h1>
<p>Each of them is an image of this server. Its name is at the end of the path, and everything else goes in the query.</p>
"#;

/// A list of bots, each with the address it comes from.
fn list(title: &str, bots: &[Options]) -> String {
    let item = |bot: &Options| {
        let address = url(BOTS, bot).replace('&', "&amp;");

        format!(
            "<li><img src=\"{address}\" alt=\"{}\"><a href=\"{address}\">{address}</a></li>\n",
            bot.name
        )
    };
    let items: Vec<String> = bots.iter().map(item).collect();

    format!("<h2>{title}</h2>\n<ul>\n{}</ul>\n", items.concat())
}

fn page() -> String {
    let still = [
        Options::new("ada"),
        Options::new("grace").state(State::Love),
        Options::new("linus").finish(Finish::Crochet),
        Options::new("marta").finish(Finish::Glass).shape(Shape::Drop),
        Options::new("kiko").state(State::Waiting).badge(Badge::Question),
    ]
    .map(|bot| bot.animate(Animate::Never));
    let alive = [
        Options::new("ada").state(State::Thinking),
        Options::new("grace").state(State::Dizzy),
        Options::new("linus").finish(Finish::Plush).state(State::Searching),
        Options::new("marta").state(State::Working).shape(Shape::Hexagon),
        Options::new("kiko").state(State::Excited).shadow(true),
    ];

    TOP.to_owned() + &list("Still", &still) + &list("Alive", &alive)
}

/// What a request says before its body.
struct Head {
    method: String,
    address: String,
    /// The bot that the browser already has.
    known: Option<String>,
}

fn read_head(stream: &TcpStream) -> io::Result<Head> {
    let mut lines = BufReader::new(stream.take(LONGEST)).lines();
    let first = lines.next().unwrap_or_else(|| Err(io::ErrorKind::UnexpectedEof.into()))?;
    let mut words = first.split(' ').map(str::to_owned);
    let mut word = || words.next().unwrap_or_default();
    let [method, address] = [word(), word()];
    let mut known = None;

    for line in lines {
        let line = line?;

        match line.split_once(':') {
            Some((name, tags)) if name.eq_ignore_ascii_case("if-none-match") => {
                known = Some(tags.trim().to_owned());
            }
            None if line.is_empty() => break,
            _ => {}
        }
    }

    Ok(Head { method, address, known })
}

fn send(
    mut stream: &TcpStream,
    status: u16,
    headers: &[(&str, String)],
    body: &str,
) -> io::Result<()> {
    let lines: Vec<String> =
        headers.iter().map(|(name, value)| format!("{name}: {value}\r\n")).collect();
    let head = format!("HTTP/1.1 {status} \r\nConnection: close\r\n{}\r\n", lines.concat());

    stream.write_all((head + body).as_bytes())
}

fn answer(stream: &TcpStream) -> io::Result<()> {
    stream.set_read_timeout(Some(PATIENCE))?;
    stream.set_write_timeout(Some(PATIENCE))?;

    let Head { method, address, known } = read_head(stream)?;
    let path = address.split('?').next().unwrap_or_default();

    if path == "/" {
        return send(stream, 200, &[("Content-Type", "text/html; charset=utf-8".into())], &page());
    }

    if !path.starts_with(BOTS) {
        return send(stream, 404, &[], "There are no bots here");
    }

    let response = serve(&Request::new(&method, &address).if_none_match(known.as_deref()));

    send(stream, response.status, &response.headers, &response.body)
}

fn main() -> io::Result<()> {
    let address = env::args().nth(1).unwrap_or_else(|| ADDRESS.into());
    let listener = TcpListener::bind(&address)?;

    println!("http://{}", listener.local_addr()?);

    for stream in listener.incoming() {
        // Somebody may have left already, or there may be too many at once.
        let Ok(stream) = stream else {
            thread::sleep(PAUSE);
            continue;
        };

        thread::spawn(move || {
            // Browsers often leave before they get an answer.
            let _ = answer(&stream);
        });
    }

    Ok(())
}
