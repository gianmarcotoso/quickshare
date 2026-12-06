pub fn connectivity_check_body(path: &str) -> Option<&'static str> {
    match path {
        "/hotspot-detect.html" | "/library/test/success.html" => {
            Some("<HTML><HEAD><TITLE>Success</TITLE></HEAD><BODY>Success</BODY></HTML>")
        }
        "/connecttest.txt" => Some("Microsoft Connect Test"),
        "/ncsi.txt" => Some("Microsoft NCSI"),
        _ => None,
    }
}
