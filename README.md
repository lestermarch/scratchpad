# LM Scratchpad

A tiny, text-first blog. Rust generates static HTML from Markdown; the deployed
site needs no Rust runtime, JavaScript, database, external fonts, or framework.
The only direct Rust dependency is `pulldown-cmark`.

## Build and preview

Install [Rust](https://rustup.rs/), then run from the repository root:

```sh
cargo run --locked --release
python -m http.server 8000 --bind 127.0.0.1 --directory dist
```

Open <http://localhost:8000>. Python is only an optional local preview server,
not part of the blog or its hosting requirements.

`dist/` is generated and ignored by Git. Each successful build replaces it,
including removal of pages for deleted posts. The generator refuses to replace
an existing directory unless it contains its ownership marker. Do not put
hand-authored files in `dist/`.

## Write a post

Create `posts/YYYY-MM-DD-your-slug.md`:

```markdown
# Your plain-text title

Your first paragraph.

## A subheading

More words, with **emphasis** and [links](https://example.com).
```

Use real calendar dates and unique lowercase, hyphen-separated slugs.
The first line is the title, not Markdown-formatted metadata. The rest is the
body. No front matter is required. All posts, including future-dated posts,
are included; keep unfinished drafts outside `posts/`.

The newest post is the homepage. Permalinks use `/posts/your-slug/`; the archive
is newest first, with alphabetical slug ordering for same-day posts. Generated
links are relative, so hosting under a subpath works without configuration.
Write links between posts as `../other-slug/`. The generator adjusts relative
Markdown links and image URLs when the newest post appears on the homepage.
The MVP does not copy local image assets; use HTTPS image URLs for now.

Raw HTML in Markdown is displayed as text, and executable URL schemes are
blocked. The generated content security policy disallows scripts and permits
HTTPS images. Markdown files remain trusted repository content.

Replace the two clearly labelled starter posts with your own writing.
Edit `SITE_TITLE` and `SUBTITLE` in `src/main.rs` to change the site identity.

## Design and typography

An original dark layout inspired by the quiet editorial spacing of
[SN Scratchpad](https://snscratchpad.com/): a generous masthead, a narrow reading
column, subtle rules, and a date/title archive on the right. On mobile, the
archive moves above the article into a native collapsible disclosure.

[Microsoft.ai](https://microsoft.ai/news/mai-transcribe-in-dragon-copilot/) uses
Segoe Serif for editorial headings and Segoe Sans for body text. The stylesheet
uses locally installed versions of those families when available, with
Georgia and Segoe UI/system fallbacks. Exact typography therefore depends on
the reader's installed fonts. No proprietary font files are copied, bundled,
downloaded, or hotlinked.

## Checks

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

The GitHub Actions workflow runs these checks and generates a `site` artifact
on pushes to `main` and pull requests. Preview artifacts expire after seven
days and are accessible to repository readers. Actions usage and artifact
storage are subject to the account's plan and billing settings.

## Hosting

The site is published at <https://lestermarch.github.io/scratchpad/>.
Both this repository and the website are public.

Every push to `main` builds and checks the site, then deploys `dist/` using
GitHub Pages. Pull requests never deploy. You can also publish the current
`main` branch through the workflow's **Run workflow** button in GitHub Actions.
The Pages source under **Settings > Pages** is **GitHub Actions**.

Publishing permissions are restricted to the deployment job, which uses the
`github-pages` environment. No deployment secrets or application servers are
required. All Markdown files in `posts/`, including starter posts and future
dates, become publicly readable after a successful deployment.

GitHub Pages for this public repository does not require a paid GitHub plan,
subject to GitHub's usage limits. A custom domain is optional.
