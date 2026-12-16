use clap::Parser;
use pulldown_cmark::{html, Options, Parser as MdParser};
use std::fs;
use std::path::{Path, PathBuf};

/// Convert a Markdown file to HTML and open it in the browser
#[derive(Parser)]
struct Cli {
    /// Markdown file to preview
    file: PathBuf,

    /// Only write the HTML file, do not open the browser
    #[arg(long)]
    no_open: bool,
}

fn markdown_to_html(markdown: &str) -> String {
    let mut options = Options::empty();
    options.insert(Options::ENABLE_TABLES);
    options.insert(Options::ENABLE_STRIKETHROUGH);
    options.insert(Options::ENABLE_TASKLISTS);

    let parser = MdParser::new_ext(markdown, options);
    let mut body = String::new();
    html::push_html(&mut body, parser);

    format!(
        "<!DOCTYPE html>\n<html>\n<head>\n<meta charset=\"utf-8\">\n<title>Markdown Preview</title>\n\
         <style>body {{ font-family: sans-serif; max-width: 800px; margin: 2em auto; padding: 0 1em; line-height: 1.6; }}\
         pre {{ background: #f4f4f4; padding: 1em; overflow-x: auto; }}\
         code {{ background: #f4f4f4; padding: 0 0.2em; }}\
         table {{ border-collapse: collapse; }} td, th {{ border: 1px solid #ccc; padding: 0.4em; }}</style>\n\
         </head>\n<body>\n{body}</body>\n</html>\n"
    )
}

fn output_path(input: &Path) -> PathBuf {
    input.with_extension("html")
}

fn open_in_browser(path: &Path) {
    // xdg-open is the standard Linux command for opening a file with the default app
    let _ = std::process::Command::new("xdg-open").arg(path).status();
}

fn main() {
    let cli = Cli::parse();

    let markdown = match fs::read_to_string(&cli.file) {
        Ok(text) => text,
        Err(error) => {
            eprintln!("Error: could not read {}: {error}", cli.file.display());
            std::process::exit(1);
        }
    };

    let html = markdown_to_html(&markdown);
    let out = output_path(&cli.file);

    if let Err(error) = fs::write(&out, html) {
        eprintln!("Error: could not write {}: {error}", out.display());
        std::process::exit(1);
    }

    println!("Wrote {}", out.display());

    if !cli.no_open {
        open_in_browser(&out);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_heading_and_bold() {
        let html = markdown_to_html("# Title\n\n**bold**");
        assert!(html.contains("<h1>Title</h1>"));
        assert!(html.contains("<strong>bold</strong>"));
    }

    #[test]
    fn converts_table() {
        let html = markdown_to_html("| a | b |\n|---|---|\n| 1 | 2 |");
        assert!(html.contains("<table>"));
    }

    #[test]
    fn output_uses_html_extension() {
        assert_eq!(output_path(Path::new("notes.md")), PathBuf::from("notes.html"));
    }
}