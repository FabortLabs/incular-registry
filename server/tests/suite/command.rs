//! The command line program, run as people run it.

use crate::package::Package;
use std::{
    io::{BufRead, BufReader, Read, Write},
    net::TcpStream,
    path::Path,
    process::{Child, Command, Output, Stdio},
};

fn command(components: &Path, arguments: &[&str]) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_incular-registry"));
    command.arg("--components").arg(components).args(arguments);
    command
}

fn run(components: &Path, arguments: &[&str]) -> Output {
    command(components, arguments)
        .output()
        .expect("the program runs")
}

#[test]
fn build_writes_every_file() {
    let package = Package::new();
    let out = package.path().join("out/dist");
    let output = run(
        package.path(),
        &["build", "--out", out.to_str().expect("a UTF-8 path")],
    );
    assert!(output.status.success(), "{output:?}");
    for file in [
        "index.html",
        "v1/index.json",
        "v1/items/theme.json",
        "components/card_list.html",
        "previews/card_list-dark.png",
    ] {
        assert!(out.join(file).is_file(), "{file}");
    }
}

#[test]
fn build_makes_pages_for_the_icons_beside_it() {
    let package = Package::new().write(
        "dist/v1/icons/index.json",
        "{\"sets\": [{\"name\": \"dots\", \"title\": \"Dots\", \"maker\": \"Ada\", \"category\": \
         \"Emoji\", \"count\": 1, \"author\": {\"name\": \"Ada\"}, \"license\": {\"name\": \"MIT\"}}]}",
    );
    let out = package.path().join("dist");
    let arguments = ["build", "--out", out.to_str().expect("a UTF-8 path")];
    assert!(run(package.path(), &arguments).status.success());
    assert!(out.join("icons/dots.html").is_file());

    let package = package.write("dist/v1/icons/index.json", "{}");
    let output = run(package.path(), &arguments);
    let message = String::from_utf8_lossy(&output.stderr);
    assert!(
        message.contains("the icons cannot be published"),
        "{message}"
    );
}

#[test]
fn check_explains_what_is_wrong() {
    let package = Package::new();
    assert!(run(package.path(), &["check"]).status.success());
    let package = package.write("src/ui/theme.rs", "// Colors.\n");
    let output = run(package.path(), &["check"]);
    assert_eq!(output.status.code(), Some(1));
    let message = String::from_utf8_lossy(&output.stderr);
    assert!(message.contains("theme.rs"), "{message}");
    assert!(message.contains("module documentation"), "{message}");
}

/// Ends the server when a test fails too.
struct Server(Child);

impl Drop for Server {
    fn drop(&mut self) {
        // It may have ended already, which is what the test wants.
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

#[test]
fn serve_answers_and_stops_cleanly() {
    let package = Package::new();
    let child = command(package.path(), &["serve", "--listen", "127.0.0.1:0"])
        .stdout(Stdio::piped())
        .spawn()
        .expect("the server starts");
    let mut server = Server(child);
    let mut output = BufReader::new(server.0.stdout.take().expect("piped output"));
    let mut line = String::new();
    output.read_line(&mut line).expect("the server says where");
    let address = line
        .trim()
        .rsplit_once("http://")
        .expect("an address in the first line")
        .1;

    let mut stream = TcpStream::connect(address).expect("the server listens");
    stream
        .write_all(b"GET /v1/index.json HTTP/1.1\r\nHost: test\r\nConnection: close\r\n\r\n")
        .expect("the request is sent");
    let mut response = String::new();
    stream
        .read_to_string(&mut response)
        .expect("a whole response");
    assert!(response.starts_with("HTTP/1.1 200"), "{response}");
    assert!(response.contains("card_list"), "{response}");

    #[cfg(unix)]
    {
        let stopped = Command::new("kill")
            .arg(server.0.id().to_string())
            .status()
            .expect("kill runs");
        assert!(stopped.success());
        assert!(server.0.wait().expect("the server ends").success());
    }
}
