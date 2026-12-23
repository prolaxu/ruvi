//! Requests to a small server on this machine, and faked ones.

use ruvi_net::{fake, get, post, Error};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::time::{Duration, Instant};

/// Answers one request with `answer` and returns what was asked.
fn serve(answer: &'static str) -> (String, std::thread::JoinHandle<String>) {
    let server = TcpListener::bind("127.0.0.1:0").expect("a port");
    let url = format!("http://{}", server.local_addr().expect("bound"));
    let asked = std::thread::spawn(move || {
        let (stream, _) = server.accept().expect("a request");
        let mut lines = BufReader::new(&stream);
        let mut asked = String::new();
        while !asked.ends_with("\r\n\r\n") {
            lines.read_line(&mut asked).expect("a line");
        }
        let length = asked.lines().find_map(|l| {
            l.to_ascii_lowercase()
                .strip_prefix("content-length: ")?
                .parse()
                .ok()
        });
        let mut body = vec![0; length.unwrap_or(0)];
        lines.read_exact(&mut body).expect("a body");
        (&stream).write_all(answer.as_bytes()).expect("answered");
        asked + &String::from_utf8_lossy(&body)
    });
    (url, asked)
}

#[derive(serde::Serialize, serde::Deserialize, PartialEq, Debug)]
struct Post {
    id: u32,
    title: String,
}

#[test]
fn asks_and_reads_json() {
    let (url, asked) = serve(
        "HTTP/1.1 200 OK\r\nX-Page: 2\r\nContent-Length: 24\r\nConnection: close\r\n\r\n{\"id\":7,\"title\":\"Hello\"}",
    );
    let new = Post {
        id: 1,
        title: "New".into(),
    };
    let r = post(url + "/posts")
        .bearer("secret")
        .json(&new)
        .expect("JSON");
    let r = r.send().expect("an answer");
    assert_eq!(r.header("x-page"), Some("2"));
    assert_eq!(r.json::<Post>().expect("a post").id, 7);
    let asked = asked.join().expect("served");
    assert!(asked.starts_with("POST /posts HTTP/1.1"), "{asked}");
    assert!(asked.contains("Bearer secret") && asked.ends_with("{\"id\":1,\"title\":\"New\"}"));
}

#[test]
fn a_status_is_an_answer_until_it_is_asked_for() {
    let (url, _) =
        serve("HTTP/1.1 404 Not Found\r\nContent-Length: 4\r\nConnection: close\r\n\r\ngone");
    let r = get(url).send().expect("an answer");
    assert_eq!((r.status, r.text().as_str()), (404, "gone"));
    assert_eq!(r.ok(), Err(Error::Status(404)));
}

#[test]
fn big_answers_are_not_read() {
    let (url, _) =
        serve("HTTP/1.1 200 OK\r\nContent-Length: 10\r\nConnection: close\r\n\r\n0123456789");
    let r = get(url).max_bytes(9).send();
    assert!(matches!(r, Err(Error::Body(_))), "{r:?}");
}

#[test]
fn no_server_is_an_error() {
    let port = TcpListener::bind("127.0.0.1:0").expect("a port");
    let url = format!("http://{}", port.local_addr().expect("bound"));
    drop(port);
    assert!(matches!(get(url).send(), Err(Error::Network(_))));
    assert!(matches!(get("not a url").send(), Err(Error::Network(_))));
}

#[test]
fn fakes_answer_instead() {
    let all = fake("https://a.test/*").text(200, "any");
    let one = fake("https://a.test/one").method("POST").offline();
    let slow = fake("https://a.test/slow")
        .after(Duration::from_millis(30))
        .text(503, "");
    let text = |url: &str| get(url).send().map(|r| r.text());
    assert_eq!(text("https://a.test/one"), Ok("any".into()));
    assert!(post("https://a.test/one").send().is_err());
    let began = Instant::now();
    assert_eq!(get("https://a.test/slow").send().map(|r| r.status), Ok(503));
    assert!(began.elapsed() >= Duration::from_millis(30));
    drop(one);
    assert!(
        post("https://a.test/one").send().is_ok(),
        "the guard is gone"
    );
    drop((all, slow));
}
