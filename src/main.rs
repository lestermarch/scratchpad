use pulldown_cmark::{Event, Options, Parser, Tag, html};
use std::collections::HashSet;
use std::error::Error;
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

const SITE_TITLE: &str = "LM Scratchpad";
const SUBTITLE: &str = "A place for notes, ideas, and things worth remembering.";
const OUTPUT_MARKER: &str = ".lm-scratchpad-generated";
type Result<T> = std::result::Result<T, Box<dyn Error>>;

#[derive(Debug)]
struct Post {
    date: String,
    slug: String,
    title: String,
    body: String,
}

fn main() -> Result<()> {
    let count = build(Path::new("."))?;
    println!("Built {count} post(s) into dist/");
    Ok(())
}

fn parse_post(filename: &str, source: &str) -> Result<Post> {
    let stem = filename.strip_suffix(".md").ok_or("Expected a .md file")?;
    let bytes = stem.as_bytes();
    let date = bytes.get(..10).and_then(|b| std::str::from_utf8(b).ok());
    if bytes.len() < 12 || bytes[10] != b'-' || !date.is_some_and(valid_date) {
        return Err(format!("{filename}: expected YYYY-MM-DD-slug.md").into());
    }
    let slug = &stem[11..];
    if !slug
        .bytes()
        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
        || slug.starts_with('-')
        || slug.ends_with('-')
        || slug.contains("--")
    {
        return Err(format!("{filename}: use a lowercase, hyphen-separated slug").into());
    }
    let source = source.trim_start_matches('\u{feff}');
    let (heading, body) = source.split_once('\n').unwrap_or((source, ""));
    let title = heading
        .trim_end()
        .strip_prefix("# ")
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| format!("{filename}: first line must be '# A plain-text title'"))?;
    if body.trim().is_empty() {
        return Err(format!("{filename}: post body is empty").into());
    }
    Ok(Post {
        date: stem[..10].to_owned(),
        slug: slug.to_owned(),
        title: title.to_owned(),
        body: body.trim().to_owned(),
    })
}

fn valid_date(date: &str) -> bool {
    let b = date.as_bytes();
    if b.len() != 10
        || b[4] != b'-'
        || b[7] != b'-'
        || !b
            .iter()
            .enumerate()
            .all(|(i, c)| i == 4 || i == 7 || c.is_ascii_digit())
    {
        return false;
    }
    let year: u32 = date[..4].parse().unwrap_or(0);
    let month: u32 = date[5..7].parse().unwrap_or(0);
    let day: u32 = date[8..].parse().unwrap_or(0);
    let leap = year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400));
    let days = match month {
        2 if leap => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        _ => return false,
    };
    year > 0 && day > 0 && day <= days
}

fn safe_url(url: &str) -> bool {
    let url = url.trim();
    if url.chars().any(|c| c.is_control() || c == '\\') {
        return false;
    }
    match url
        .split(['/', '?', '#'])
        .next()
        .unwrap_or("")
        .split_once(':')
    {
        Some((scheme, _)) => ["http", "https", "mailto"]
            .iter()
            .any(|allowed| scheme.eq_ignore_ascii_case(allowed)),
        None => true,
    }
}

fn render_markdown(source: &str, relative_base: &str) -> String {
    let destination = |url: pulldown_cmark::CowStr<'_>| {
        if !safe_url(&url) {
            return pulldown_cmark::CowStr::from("#".to_owned());
        }
        if !relative_base.is_empty() && !url.starts_with(['/', '#', '?']) && !url.contains(':') {
            format!("{relative_base}{url}").into()
        } else {
            url.into_string().into()
        }
    };
    let events = Parser::new_ext(source, Options::ENABLE_STRIKETHROUGH).map(|event| match event {
        Event::Html(text) | Event::InlineHtml(text) => Event::Text(text),
        Event::Start(Tag::Link {
            link_type,
            dest_url,
            title,
            id,
        }) => Event::Start(Tag::Link {
            link_type,
            dest_url: destination(dest_url),
            title,
            id,
        }),
        Event::Start(Tag::Image {
            link_type,
            dest_url,
            title,
            id,
        }) => Event::Start(Tag::Image {
            link_type,
            dest_url: destination(dest_url),
            title,
            id,
        }),
        other => other,
    });
    let mut output = String::new();
    html::push_html(&mut output, events);
    output
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

fn display_date(date: &str) -> String {
    let months = [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ];
    let month = date[5..7].parse::<usize>().unwrap() - 1;
    format!("{} {} {}", &date[8..], months[month], &date[..4])
}

fn page(posts: &[Post], current: usize, home: bool) -> String {
    let post = &posts[current];
    let root = if home { "./" } else { "../../" };
    let mut archive = String::new();
    for (index, item) in posts.iter().enumerate() {
        let selected = if index == current {
            " aria-current=\"page\""
        } else {
            ""
        };
        let _ = write!(
            archive,
            "<li><a href=\"{root}posts/{}/\"{selected}><time datetime=\"{}\">{}</time><span>{}</span></a></li>",
            item.slug,
            item.date,
            display_date(&item.date),
            escape(&item.title)
        );
    }
    let mut neighbours = String::new();
    if let Some(older) = posts.get(current + 1) {
        let _ = write!(
            neighbours,
            "<a href=\"{root}posts/{}/\"><span>Older note</span>{}</a>",
            older.slug,
            escape(&older.title)
        );
    }
    if current > 0 {
        let newer = &posts[current - 1];
        let _ = write!(
            neighbours,
            "<a href=\"{root}posts/{}/\"><span>Newer note</span>{}</a>",
            newer.slug,
            escape(&newer.title)
        );
    }
    format!(
        r##"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta name="color-scheme" content="dark">
<meta name="description" content="{subtitle}">
<meta http-equiv="Content-Security-Policy" content="default-src 'none'; style-src 'self'; img-src 'self' https:; font-src 'self'; base-uri 'none'; form-action 'none'">
<title>{title} | {site}</title>
<link rel="stylesheet" href="{root}style.css">
</head>
<body>
<a class="skip-link" href="#main">Skip to content</a>
<div class="shell">
<header class="site-header">
<a class="wordmark" href="{root}">{site}</a>
<p>{subtitle}</p>
</header>
<div class="layout">
<main id="main" tabindex="-1">
<article>
<header class="post-header">
<p class="eyebrow"><time datetime="{date}">{display_date}</time></p>
<h1>{title}</h1>
</header>
<div class="prose">{body}</div>
</article>
<nav class="neighbours" aria-label="Adjacent posts">{neighbours}</nav>
</main>
<aside class="archive">
<details open>
<summary>All notes <span>{count:02}</span></summary>
<nav aria-label="Posts by date"><ol>{archive}</ol></nav>
</details>
</aside>
</div>
<footer><a href="{root}">{site}</a><span>Just words on a page.</span></footer>
</div>
</body>
</html>
"##,
        subtitle = escape(SUBTITLE),
        title = escape(&post.title),
        site = escape(SITE_TITLE),
        date = post.date,
        display_date = display_date(&post.date),
        body = render_markdown(
            &post.body,
            &if home {
                format!("posts/{}/", post.slug)
            } else {
                String::new()
            }
        ),
        count = posts.len(),
    )
}

fn build(root: &Path) -> Result<usize> {
    let mut posts = Vec::new();
    let mut slugs = HashSet::new();
    for entry in fs::read_dir(root.join("posts"))? {
        let path = entry?.path();
        if path.extension().is_none_or(|ext| ext != "md") || !path.is_file() {
            continue;
        }
        let filename = path
            .file_name()
            .and_then(|s| s.to_str())
            .ok_or("Invalid UTF-8 filename")?;
        let post = parse_post(filename, &fs::read_to_string(&path)?)?;
        if !slugs.insert(post.slug.clone()) {
            return Err(format!("Duplicate slug: {}", post.slug).into());
        }
        posts.push(post);
    }
    if posts.is_empty() {
        return Err("Add at least one Markdown post to posts/".into());
    }
    posts.sort_by(|a, b| b.date.cmp(&a.date).then_with(|| a.slug.cmp(&b.slug)));
    let output = root.join("dist");
    if let Ok(metadata) = fs::symlink_metadata(&output) {
        if metadata.file_type().is_symlink() || !output.join(OUTPUT_MARKER).is_file() {
            return Err("Refusing to replace dist/: not a generator-owned directory".into());
        }
        fs::remove_dir_all(&output)?;
    }
    fs::create_dir_all(&output)?;
    fs::write(output.join(OUTPUT_MARKER), "Generated by lm-scratchpad\n")?;
    fs::write(output.join(".nojekyll"), "")?;
    fs::write(output.join("style.css"), include_str!("../style.css"))?;
    fs::write(output.join("index.html"), page(&posts, 0, true))?;
    for (index, post) in posts.iter().enumerate() {
        let directory = output.join("posts").join(&post.slug);
        fs::create_dir_all(&directory)?;
        fs::write(directory.join("index.html"), page(&posts, index, false))?;
    }
    Ok(posts.len())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicUsize, Ordering};

    struct Fixture(PathBuf);

    impl Fixture {
        fn new() -> Self {
            static NEXT: AtomicUsize = AtomicUsize::new(0);
            let path = std::env::temp_dir().join(format!(
                "lm-scratchpad-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir_all(path.join("posts")).unwrap();
            Self(path)
        }

        fn post(&self, name: &str, content: &str) {
            fs::write(self.0.join("posts").join(name), content).unwrap();
        }
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn validates_dates_slugs_and_required_content() {
        for date in ["2024-02-29", "2000-02-29", "2026-12-16"] {
            assert!(valid_date(date), "{date}");
        }
        for date in [
            "1900-02-29",
            "2026-02-29",
            "2026-04-31",
            "0000-01-01",
            "2026-00-01",
        ] {
            assert!(!valid_date(date), "{date}");
        }
        for name in [
            "2026-12-16-.md",
            "2026-12-16-Bad.md",
            "2026-12-16-a--b.md",
            "2026-12-16-../bad.md",
            "2026-12-16--bad.md",
            "2026-12-16-bad-.md",
            "2026-02-30-note.md",
            "not-a-date.md",
            "2026-12-\u{00e9}\u{00e9}-note.md",
        ] {
            assert!(parse_post(name, "# Title\nBody").is_err(), "{name}");
        }
        assert!(parse_post("2026-12-16-note.md", "No heading\nBody").is_err());
        assert!(parse_post("2026-12-16-note.md", "# Title\n").is_err());
        let post = parse_post("2026-12-16-note.md", "\u{feff}# Title\r\n\r\n**Body**").unwrap();
        assert_eq!(post.title, "Title");
        assert!(render_markdown(&post.body, "").contains("<strong>Body</strong>"));
    }

    #[test]
    fn escapes_metadata_and_blocks_executable_markdown() {
        let post = parse_post(
            "2026-12-16-note.md",
            "# <A & \"B\">\n<script>alert(1)</script>\n\n[bad](javascript:alert%281%29)\n\n[good](https://example.com)",
        ).unwrap();
        let output = page(&[post], 0, true);
        assert!(output.contains("&lt;A &amp; &quot;B&quot;&gt;"));
        assert!(!output.contains("<script>"));
        assert!(!output.contains("href=\"javascript:"));
        assert!(output.contains("href=\"https://example.com\""));
        assert!(!safe_url("JaVaScRiPt:alert(1)"));
        assert!(!safe_url("java\tscript:alert(1)"));
        assert!(!safe_url("data:text/html,test"));
    }

    #[test]
    fn builds_latest_home_sorted_archive_and_nested_links() {
        let fixture = Fixture::new();
        fixture.post("2026-01-01-older.md", "# Older\nOld body.");
        fixture.post(
            "2026-12-16-newer.md",
            "# Newer\n[Older](../older/)\n\n![Photo](photo.jpg)",
        );
        assert_eq!(build(&fixture.0).unwrap(), 2);
        let home = fs::read_to_string(fixture.0.join("dist/index.html")).unwrap();
        assert!(home.contains("<h1>Newer</h1>"));
        assert!(
            home.find("<span>Newer</span>").unwrap() < home.find("<span>Older</span>").unwrap()
        );
        assert!(home.contains("href=\"./posts/older/\""));
        assert!(home.contains("href=\"posts/newer/../older/\""));
        assert!(home.contains("src=\"posts/newer/photo.jpg\""));
        let older = fs::read_to_string(fixture.0.join("dist/posts/older/index.html")).unwrap();
        assert!(older.contains("href=\"../../style.css\""));
        assert!(older.contains("href=\"../../posts/newer/\""));
        assert!(older.contains("aria-current=\"page\""));
        fs::remove_file(fixture.0.join("posts/2026-01-01-older.md")).unwrap();
        build(&fixture.0).unwrap();
        assert!(!fixture.0.join("dist/posts/older").exists());
    }

    #[test]
    fn rejects_duplicates_and_preserves_output_on_invalid_input() {
        let fixture = Fixture::new();
        fixture.post("2026-12-16-note.md", "# Valid\nBody.");
        build(&fixture.0).unwrap();
        let original = fs::read(fixture.0.join("dist/index.html")).unwrap();
        fixture.post("2026-12-17-note.md", "# Duplicate\nBody.");
        assert!(
            build(&fixture.0)
                .unwrap_err()
                .to_string()
                .contains("Duplicate slug")
        );
        assert_eq!(
            fs::read(fixture.0.join("dist/index.html")).unwrap(),
            original
        );
    }

    #[test]
    fn refuses_empty_input_and_unowned_output_directory() {
        let fixture = Fixture::new();
        assert!(build(&fixture.0).is_err());
        fixture.post("2026-12-16-note.md", "# Note\nBody.");
        fs::create_dir(fixture.0.join("dist")).unwrap();
        fs::write(fixture.0.join("dist/keep.txt"), "Keep me").unwrap();
        assert!(build(&fixture.0).is_err());
        assert!(fixture.0.join("dist/keep.txt").is_file());
    }
}
