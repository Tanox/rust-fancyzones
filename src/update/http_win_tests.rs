use super::*;

#[test]
fn parses_https_and_http_urls() {
    let https =
        parse_url("https://api.github.com/repos/sutchan/rust-fancyzones/releases/latest").unwrap();
    assert!(https.secure);
    assert_eq!(https.host, "api.github.com");
    assert_eq!(https.port, 443);
    assert_eq!(https.path, "/repos/sutchan/rust-fancyzones/releases/latest");

    let local = parse_url("http://127.0.0.1:8080/feed.json?x=1").unwrap();
    assert!(!local.secure);
    assert_eq!(local.host, "127.0.0.1");
    assert_eq!(local.port, 8080);
    assert_eq!(local.path, "/feed.json?x=1");

    assert!(parse_url("ftp://example.invalid/a").is_err());
    assert!(parse_url("http:///nohost").is_err());
}
