//! Config canary. The six `config/<env>.yaml` files are the security policy
//! (headers, timeout, rate limit, caching, what the visitor IP is read from),
//! and nothing else reads them before a deploy. These tests load each file
//! through Loco's own loader and assert the baseline every environment must
//! keep, plus the deliberate differences between them. A typo fails here
//! instead of on the server; a `cache_control` value that is not a valid
//! header fails here instead of silently becoming Loco's one-year default.
//! The app's CSP (src-tauri/tauri.conf.json) is checked against the
//! address its start page asks.
//!
//! Staging and production read their secrets from the environment with no
//! defaults. Setting process environment variables from a multi-threaded
//! test binary is unsound, so instead of Loco's `Config::from_folder` the
//! YAML is rendered here with the same Tera setup Loco uses, except that
//! `get_env` answers from a placeholder table before it looks at the real
//! environment. The result is deserialized into Loco's own `Config`, so
//! every field still goes through Loco's types.

use std::path::Path;

use app::{
    deploy_checks::{PLACEHOLDER, SECRETS},
    settings::Settings,
    views::layout::APP_NAME,
};
use axum::http::HeaderValue;
use loco_rs::{
    config::{Config, MailerTls, WorkerMode},
    controller::middleware::{limit_payload::DefaultBodyLimitKind, remote_ip::ClientIpSource},
    environment::Environment,
};
use rstest::rstest;
use tera::{Context, Kwargs, State, Tera, TeraResult, Value};

/// The variables staging and production require. Placeholders: nothing
/// connects to them.
const PLACEHOLDERS: &[(&str, &str)] = &[
    ("HOST", "https://example.test"),
    ("DATABASE_URL", "sqlite://canary.sqlite?mode=rwc"),
    // Each server's own folder by default (src/uploads.rs).
    ("UPLOADS_PATH", "/var/lib/app-canary/uploads"),
    ("MAILER_HOST", "smtp.example.test"),
    ("MAILER_USER", "canary"),
    ("MAILER_PASSWORD", "canary"),
    // A sender: `settings.mail.from` is validated as one at boot.
    ("MAILER_FROM", "TODO App <canary@example.test>"),
];

/// The CSP of everything that is not a page (pages send their own): the
/// files, robots.txt, the JSON API, the not-found line and the 429 page.
const FALLBACK_CSP: &str = "default-src 'none'; style-src 'self'; img-src 'self'; font-src 'self'; frame-ancestors 'none'; base-uri 'none'; form-action 'none'";

/// A page's CSP, whole, as every deployed config and the browser tests'
/// write it (`settings.security.content_security_policy`): a wider policy
/// turns this red, not only a missing piece. `{connect}` is `'self'`, plus
/// the watch loop's reload socket locally ([`page_csp`]).
const PAGE_CSP: &str = "default-src 'none'; script-src 'self' 'nonce-{nonce}' 'wasm-unsafe-eval'; style-src 'self'; img-src 'self' data:; font-src 'self'; manifest-src 'self'; connect-src {connect}; object-src 'none'; base-uri 'self'; form-action 'self'; frame-ancestors 'none'";

/// [`PAGE_CSP`] for `env`: development and test reach the watch loop's
/// reload socket too ([`reload_port`]).
fn page_csp(env: &Environment) -> String {
    let connect = if matches!(env, Environment::Development | Environment::Test) {
        let port = reload_port();
        format!("'self' ws://localhost:{port} ws://127.0.0.1:{port}")
    } else {
        "'self'".to_owned()
    };
    PAGE_CSP.replace("{connect}", &connect)
}

/// `get_env(name="VAR", default="fallback")` with the placeholder table in
/// place of the process environment, which is never read: a `HOST`, `PORT`
/// or `E2E_*` set in the shell changes nothing a test reads (as the sister
/// projects read none, 2026-12-09). Same semantics as Loco's otherwise.
fn get_env(kwargs: Kwargs, _state: &State<'_>) -> TeraResult<Value> {
    let name: String = kwargs.must_get("name")?;
    let placeholder = PLACEHOLDERS
        .iter()
        .find(|(key, _)| *key == name)
        .map(|(_, value)| (*value).to_owned());
    match placeholder {
        Some(value) => Ok(Value::from(value)),
        None => kwargs.get::<Value>("default")?.ok_or_else(|| {
            tera::Error::message(format!(
                "environment variable `{name}` not found and no `default` was given"
            ))
        }),
    }
}

fn staging() -> Environment {
    Environment::Any("staging".into())
}

/// Staging's twin on its own subdomain (docs/dev-server.md).
fn dev_server() -> Environment {
    Environment::Any("dev-server".into())
}

/// The browser tests' environment (config/e2e.yaml, e2e/run.sh): local
/// like development, on its own port, folder and database.
fn e2e() -> Environment {
    Environment::Any(app::settings::E2E.into())
}

/// Loco's configs use YAML-safe `<%= expr %>` tags, which its loader turns
/// into Tera's `{{ expr }}` before rendering. That translation is private
/// to Loco; ours only needs the interpolation form, so a statement or
/// comment tag (`<% %>`, `<%# %>`) is refused rather than mis-rendered.
fn to_tera_syntax(path: &Path, content: &str) -> String {
    assert!(
        !content.contains("<% ") && !content.contains("<%#"),
        "{}: only `<%= expr %>` tags are supported by this canary",
        path.display()
    );
    content.replace("<%=", "{{").replace("%>", "}}")
}

fn config_path(env: &Environment) -> std::path::PathBuf {
    Path::new("config").join(format!("{env}.yaml"))
}

/// `get_env` answering the file's own `default` where it gives one, the
/// placeholder otherwise: the config as it boots with nothing set.
fn get_env_or_default(kwargs: Kwargs, state: &State<'_>) -> TeraResult<Value> {
    match kwargs.get::<Value>("default")? {
        Some(default) => Ok(default),
        None => get_env(kwargs, state),
    }
}

/// The config file as YAML text, `get_env` answered from the placeholders.
fn render(env: &Environment) -> String {
    render_with(env, get_env)
}

/// The same, the file's own defaults in front of the placeholders.
fn render_defaults(env: &Environment) -> String {
    render_with(env, get_env_or_default)
}

fn render_with(env: &Environment, get_env: fn(Kwargs, &State<'_>) -> TeraResult<Value>) -> String {
    let path = config_path(env);
    let content = std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("{}: cannot read: {e}", path.display()));
    let template = to_tera_syntax(&path, &content);
    let mut tera = Tera::default();
    tera.register_function("get_env", get_env);
    tera.add_raw_template("config", &template)
        .unwrap_or_else(|e| panic!("{}: not a Tera template: {e}", path.display()));
    tera.render("config", &Context::new())
        .unwrap_or_else(|e| panic!("{}: does not render: {e}", path.display()))
}

fn load(env: &Environment) -> Config {
    serde_yaml::from_str(&render(env))
        .unwrap_or_else(|e| panic!("{}: not a Loco config: {e}", config_path(env).display()))
}

/// The tests' database is named by `TEST_DATABASE_URL` alone, with its own
/// default, never by `DATABASE_URL`: the test config truncates and
/// recreates its database, so a `DATABASE_URL` set for another command
/// would point the tests at that file and empty it (the maintainer's call,
/// 2026-12-09, every project the same).
#[test]
fn the_tests_database_is_their_own_variables() {
    let yaml = std::fs::read_to_string(config_path(&Environment::Test)).expect("test.yaml");
    let line = r#"uri: <%= get_env(name="TEST_DATABASE_URL", default="sqlite://app_test.sqlite?mode=rwc") %>"#;
    assert_eq!(
        yaml.lines().filter(|l| l.trim() == line).count(),
        1,
        "config/test.yaml: not `{line}`"
    );
    assert!(
        !yaml
            .lines()
            .filter(|l| !l.trim_start().starts_with('#'))
            .any(|l| l.contains(r#"name="DATABASE_URL""#)),
        "config/test.yaml reads DATABASE_URL"
    );
    let database = load(&Environment::Test).database;
    assert_eq!(database.uri, "sqlite://app_test.sqlite?mode=rwc");
    assert!(database.dangerously_truncate && database.dangerously_recreate);
}

/// Every key under a config's `middlewares` (a layer, a setting, a header)
/// is named in a code line of this file, so a policy change in a config
/// comes with its test here (CLAUDE.md; a guard since 2026-12-10).
#[test]
fn every_middleware_key_is_named_in_these_tests() {
    let own: Vec<&str> = include_str!("config.rs")
        .lines()
        .filter(|line| !line.trim_start().starts_with("//"))
        .collect();
    let named = |key: &str| {
        own.iter().any(|line| {
            line.match_indices(key).any(|(at, _)| {
                let word = |c: char| c.is_ascii_alphanumeric() || c == '_' || c == '-';
                !line[..at].ends_with(word) && !line[at + key.len()..].starts_with(word)
            })
        })
    };
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("config");
    let mut unnamed = Vec::new();
    let mut keys = 0;
    for path in files_below(&dir) {
        let text =
            std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        let mut block: Option<usize> = None;
        for line in text.lines() {
            let indent = line.len() - line.trim_start().len();
            let body = line.trim();
            if body.is_empty() || body.starts_with('#') {
                continue;
            }
            match block {
                Some(start) if indent <= start => block = None,
                Some(_) => {
                    if let Some((key, _)) = body.split_once(':')
                        && !key.starts_with('-')
                        && !key.contains(' ')
                    {
                        keys += 1;
                        if !named(key) {
                            let file = path.file_name().unwrap_or_default().to_string_lossy();
                            unnamed.push(format!("config/{file}: {key}"));
                        }
                    }
                    continue;
                }
                None => {}
            }
            if body == "middlewares:" {
                block = Some(indent);
            }
        }
    }
    assert!(
        unnamed.is_empty(),
        "middleware keys no test in tests/config.rs names:\n{}",
        unnamed.join("\n")
    );
    // Six configs' layers and their settings, not none.
    assert!(keys >= 100, "only {keys} keys read");
}

/// The database pool: ten connections wherever the app serves, development
/// and the browser tests included, so it runs locally as deployed; one in
/// the tests, where code that holds a connection while it asks for another
/// fails at once (the maintainer's call, 2026-12-09, as the sister projects
/// pin it).
#[rstest]
#[case::development(Environment::Development, 10)]
#[case::test_env(Environment::Test, 1)]
#[case::e2e(e2e(), 10)]
#[case::dev_server(dev_server(), 10)]
#[case::staging(staging(), 10)]
#[case::production(Environment::Production, 10)]
fn the_pool_is_ten_connections_and_one_in_the_tests(#[case] env: Environment, #[case] max: u32) {
    assert_eq!(
        load(&env).database.max_connections,
        max,
        "{env}: database.max_connections"
    );
}

/// The mail secrets, which staging and production require and the dev
/// server holds placeholders for.
const MAIL_SECRETS: [&str; 4] = [
    "MAILER_HOST",
    "MAILER_USER",
    "MAILER_PASSWORD",
    "MAILER_FROM",
];

/// Staging takes production's shape (the maintainer's call, 2026-12-09:
/// three servers, three jobs): the mail secrets each required with no
/// default, so it boots only as production would, and production's logs,
/// info and JSON with no backtraces.
#[test]
fn staging_is_shaped_like_production() {
    for env in [staging(), Environment::Production] {
        let text = std::fs::read_to_string(config_path(&env)).expect("the config");
        for name in MAIL_SECRETS {
            assert!(
                required_variables(&text).contains(&name.to_owned()),
                "{env}: {name} must be required, with no default"
            );
        }
        let logger = load(&env).logger;
        assert!(!logger.pretty_backtrace, "{env}: no backtraces");
        assert_eq!(
            serde_json::to_value(&logger.level).ok(),
            Some(serde_json::json!("info")),
            "{env}: info"
        );
        assert_eq!(
            serde_json::to_value(&logger.format).ok(),
            Some(serde_json::json!("json")),
            "{env}: JSON"
        );
    }
}

/// The dev server is work in progress on a server: debug logs, readable,
/// with backtraces, and placeholders for the mail, so it boots with no
/// mail account and its own host (the maintainer's call, 2026-12-09).
#[test]
fn the_dev_server_keeps_its_debug_logs_and_placeholders() {
    let text = std::fs::read_to_string(config_path(&dev_server())).expect("dev-server.yaml");
    assert!(
        required_variables(&text).is_empty(),
        "dev-server: every variable has a default"
    );
    for name in MAIL_SECRETS {
        assert!(
            text.contains(&format!(r#"get_env(name="{name}", default="#)),
            "dev-server: {name}'s placeholder"
        );
    }
    let logger = load(&dev_server()).logger;
    assert!(logger.pretty_backtrace, "dev-server: backtraces");
    assert_eq!(
        serde_json::to_value(&logger.level).ok(),
        Some(serde_json::json!("debug")),
        "dev-server: debug"
    );
}

/// Each server's own address and its mailbox, by value, as it boots with
/// nothing set: the dev-server's, staging's and production's hosts, none
/// another's, and the security contact reports go to. The template's
/// `example.com`, which production's boot refuses until a project names
/// its own (`deploy_checks`); a project pins its own here (as an islands
/// app on this stack pins its, 2026-12-10).
#[test]
fn each_server_names_its_own_host_and_mailbox() {
    for (env, host) in [
        (dev_server(), "https://dev.example.com"),
        (staging(), "https://stg.example.com"),
        (Environment::Production, "https://example.com"),
    ] {
        let config: Config = serde_yaml::from_str(&render_defaults(&env))
            .unwrap_or_else(|e| panic!("{}: not a Loco config: {e}", config_path(&env).display()));
        assert_eq!(config.server.host, host, "{env}");
        let settings = Settings::from_config(&config).expect("settings");
        assert_eq!(
            settings.security.contact, "mailto:security@example.com",
            "{env}"
        );
    }
}

/// The variables a config reads with `get_env` and no `default`, which
/// refuse the boot when unset: its code lines alone, a comment naming one
/// left out.
fn required_variables(config: &str) -> Vec<String> {
    variables(config)
        .into_iter()
        .filter_map(|(name, required)| required.then_some(name))
        .collect()
}

/// Every variable a config reads with `get_env`, and whether it has no
/// `default`: its code lines alone.
fn variables(config: &str) -> Vec<(String, bool)> {
    config
        .lines()
        .filter(|line| !line.trim_start().starts_with('#'))
        .flat_map(|line| line.split("get_env(").skip(1))
        .filter_map(|call| {
            let call = call.split(')').next()?;
            let name = call.split("name=\"").nth(1)?.split('"').next()?;
            Some((name.to_owned(), !call.contains("default=")))
        })
        .collect()
}

/// A deployed environment's example secrets file names every variable its
/// config requires, set or commented, and only names its config reads;
/// every secret the boot checks, a `replace_me` for none other; and
/// nothing a shell can't read:
/// each line a comment, blank, or `NAME=value`, since the deploy docs load
/// it with `. ./secrets.env`. An islands app on this stack lost both
/// (2026-10-30): a required `PUSH_KEY` missing from its examples, a server
/// made from them never starting, and a comment without its `#` stopping
/// every command after it (docs/push.md).
#[rstest]
#[case::dev_server(dev_server())]
#[case::staging(staging())]
#[case::production(Environment::Production)]
fn every_required_variable_is_in_the_example_secrets(#[case] env: Environment) {
    let config = std::fs::read_to_string(config_path(&env)).expect("the config");
    let path = format!("secrets.{env}.env.example");
    let example = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    for (number, line) in example.lines().enumerate() {
        let line = line.trim();
        let assignment = line.split_once('=').is_some_and(|(name, _)| {
            !name.is_empty()
                && name
                    .chars()
                    .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')
        });
        assert!(
            line.is_empty() || line.starts_with('#') || assignment,
            "{path}:{}: neither a comment nor NAME=value, which `. ./secrets.env` stops on: {line}",
            number + 1
        );
    }
    let named: Vec<&str> = example
        .lines()
        .filter_map(|line| line.trim_start_matches(['#', ' ']).split_once('='))
        .map(|(name, _)| name)
        .collect();
    for name in required_variables(&config) {
        assert!(
            named.contains(&name.as_str()),
            "{env}: config/{env}.yaml requires {name} (no default), which {path} doesn't name"
        );
    }
    // The other way: every name the example sets is one the config reads,
    // so a renamed or dropped variable leaves no line that sets nothing.
    let read: Vec<String> = variables(&config)
        .into_iter()
        .map(|(name, _)| name)
        .collect();
    for name in &named {
        assert!(
            read.iter().any(|read| read == name),
            "{path} names {name}, which config/{env}.yaml never reads"
        );
    }
    // The boot's own: every secret it checks named, and a value left at
    // the placeholder only for one of them, so a placeholder added for
    // another is refused at boot too, never left to fail later (as an
    // islands app on this stack checks them, 2026-12-10).
    for secret in SECRETS {
        assert!(named.contains(&secret), "{path}: no {secret}");
    }
    for (name, value) in example
        .lines()
        .filter(|line| !line.trim_start().starts_with('#'))
        .filter_map(|line| line.trim().split_once('='))
    {
        assert!(
            !value.contains(PLACEHOLDER) || SECRETS.contains(&name),
            "{path}: {name} is left at `{PLACEHOLDER}`, which the boot never checks (deploy_checks::SECRETS)"
        );
    }
}

/// Every file below `dir`, the generated and built ones aside (`gen/`, the
/// phones' projects, made again from `tauri.conf.json`; `target/`).
fn files_below(dir: &Path) -> Vec<std::path::PathBuf> {
    let mut found = Vec::new();
    for entry in std::fs::read_dir(dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display())) {
        let path = entry.expect("a directory entry").path();
        if path.is_dir() {
            if !path.ends_with("gen") && !path.ends_with("target") {
                found.extend(files_below(&path));
            }
        } else {
            found.push(path);
        }
    }
    found
}

/// Every value the template leaves to each app reads `TODO` (`TODO App`, or
/// a sentence starting `"TODO:`), and sits in a file "Start a new project"
/// (docs/development.md) names, so the checklist misses none. The boot
/// check that refuses one (src/deploy_checks.rs) is the marker's home.
#[test]
fn every_todo_value_is_on_the_new_projects_checklist() {
    let guide = std::fs::read_to_string("docs/development.md").expect("the guide");
    let checklist = guide
        .split("## Start a new project")
        .nth(1)
        .and_then(|rest| rest.split("\n## ").next())
        .expect("the checklist");
    let mut missing = Vec::new();
    for dir in ["src", "config", "src-tauri"] {
        for path in files_below(Path::new(dir)) {
            let Ok(text) = std::fs::read_to_string(&path) else {
                continue; // not text: an icon, a font
            };
            let name = path.display().to_string();
            let marked = text.contains("TODO App") || text.contains("\"TODO:");
            if marked && name != "src/deploy_checks.rs" && !checklist.contains(&format!("`{name}`"))
            {
                missing.push(name);
            }
        }
    }
    assert!(
        missing.is_empty(),
        "a TODO value in a file \"Start a new project\" doesn't name: {missing:?}"
    );
}

/// The value after `marker` on the first line of `path` holding it, its
/// quotes aside.
fn set_in(path: &str, marker: &str) -> String {
    let text = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{path}: {e}"));
    text.lines()
        .find_map(|line| line.trim().strip_prefix(marker))
        .map(|value| value.trim().trim_matches('"').to_string())
        .unwrap_or_else(|| panic!("{path}: no `{marker}`"))
}

/// The folder each environment serves its files from is the one its
/// process reads the build from (`assets::one_site_folder`, checked at
/// boot), each read where it is set: a server's unit, in its deploy doc
/// (`Environment=LEPTOS_SITE_ROOT=`), development's `Cargo.toml`
/// (`site-root`), the browser tests' and the scan's `e2e/lib/site.sh`
/// (`export LEPTOS_SITE_ROOT=`). The test environment serves none. As an
/// islands app on this stack pins them.
#[test]
fn every_environment_serves_the_folder_its_build_is_read_from() {
    for (env, root) in [
        (
            dev_server(),
            set_in("docs/dev-server.md", "Environment=LEPTOS_SITE_ROOT="),
        ),
        (
            staging(),
            set_in("docs/staging.md", "Environment=LEPTOS_SITE_ROOT="),
        ),
        (
            Environment::Production,
            set_in("docs/production.md", "Environment=LEPTOS_SITE_ROOT="),
        ),
        (
            Environment::Development,
            set_in("Cargo.toml", "site-root ="),
        ),
        (e2e(), set_in("e2e/lib/site.sh", "export LEPTOS_SITE_ROOT=")),
    ] {
        let config = load(&env);
        let served = config
            .server
            .middlewares
            .static_assets
            .as_ref()
            .filter(|files| files.enable)
            .map(|files| files.folder.path.as_path());
        assert!(served.is_some(), "{env}: no static files");
        app::assets::one_site_folder(served, &root).unwrap_or_else(|e| panic!("{env}: {e}"));
    }
    assert!(
        load(&Environment::Test)
            .server
            .middlewares
            .static_assets
            .is_none_or(|files| !files.enable),
        "the test environment serves files"
    );
}

/// The reading itself: a call without a default is required, one with a
/// default or in a comment is not.
#[test]
fn a_required_variable_is_a_get_env_without_a_default() {
    let config = r#"
# `get_env(name="X")` with no default fails at startup
a: '<%= get_env(name="NEEDED") %>'
b: '<%= get_env(name="OPTIONAL", default="x") %>'
c: '<%= get_env(name="TWO") %> <%= get_env(name="THREE", default="") %>'
"#;
    assert_eq!(required_variables(config), ["NEEDED", "TWO"]);
}

#[rstest]
#[case::development(Environment::Development)]
// `case::test` would make rstest drop the function without a warning.
#[case::test_env(Environment::Test)]
#[case::e2e(e2e())]
#[case::dev_server(dev_server())]
#[case::staging(staging())]
#[case::production(Environment::Production)]
fn every_environment_keeps_the_security_baseline(#[case] env: Environment) {
    let config = load(&env);
    let server = &config.server;
    let mw = &server.middlewares;

    assert_eq!(
        server.ident.as_deref(),
        Some(""),
        "{env}: server.ident must be empty so X-Powered-By is not sent"
    );

    let headers = mw
        .secure_headers
        .as_ref()
        .unwrap_or_else(|| panic!("{env}: secure_headers block missing"));
    assert!(headers.enable, "{env}: secure_headers disabled");
    assert_eq!(headers.preset, "github", "{env}: secure_headers preset");
    let overrides = headers
        .overrides
        .as_ref()
        .unwrap_or_else(|| panic!("{env}: secure_headers.overrides missing"));
    for (name, value) in [
        ("Content-Security-Policy", FALLBACK_CSP),
        ("X-Frame-Options", "DENY"),
        ("Referrer-Policy", "strict-origin-when-cross-origin"),
        (
            "Permissions-Policy",
            "camera=(), microphone=(), geolocation=()",
        ),
        ("Cross-Origin-Opener-Policy", "same-origin"),
        ("Cross-Origin-Resource-Policy", "same-origin"),
        ("Cross-Origin-Embedder-Policy", "require-corp"),
        (
            "Strict-Transport-Security",
            "max-age=31536000; includeSubDomains; preload",
        ),
    ] {
        assert_eq!(
            overrides.get(name).map(String::as_str),
            Some(value),
            "{env}: override {name}"
        );
    }
    for (name, value) in overrides {
        HeaderValue::from_str(value)
            .unwrap_or_else(|e| panic!("{env}: override {name} is not a valid header: {e}"));
    }
    // The agreed eight and no more, `X-Robots-Tag` beside them on the test
    // servers alone (`only_the_online_test_copies_hide_from_search_engines`):
    // a ninth, an `Access-Control-Allow-Origin` say, would go on every
    // answer (as an islands app on this stack holds it).
    let mut named: Vec<&str> = overrides
        .keys()
        .map(String::as_str)
        .filter(|name| *name != "X-Robots-Tag")
        .collect();
    named.sort_unstable();
    assert_eq!(
        named,
        [
            "Content-Security-Policy",
            "Cross-Origin-Embedder-Policy",
            "Cross-Origin-Opener-Policy",
            "Cross-Origin-Resource-Policy",
            "Permissions-Policy",
            "Referrer-Policy",
            "Strict-Transport-Security",
            "X-Frame-Options",
        ],
        "{env}: the headers every answer carries"
    );

    // Loco's middlewares no file writes stay as Loco has them: no CORS, a
    // handler's panic caught as a 500, the request log and its id on. A
    // block switching one, in any file, fails here.
    assert!(
        mw.cors.as_ref().is_none_or(|cors| !cors.enable),
        "{env}: CORS on"
    );
    assert!(
        mw.catch_panic.as_ref().is_none_or(|catch| catch.enable),
        "{env}: a handler's panic not caught"
    );
    assert!(
        mw.logger.as_ref().is_none_or(|logger| logger.enable),
        "{env}: the request log off"
    );
    assert!(
        mw.request_id.as_ref().is_none_or(|id| id.enable),
        "{env}: the request id off"
    );

    let timeout = mw
        .timeout_request
        .as_ref()
        .unwrap_or_else(|| panic!("{env}: timeout_request block missing"));
    assert!(timeout.enable, "{env}: timeout_request disabled");
    assert_eq!(timeout.timeout, 15_000, "{env}: timeout_request.timeout ms");

    // Without the block Loco allows 2 MB; the JSON API needs a few hundred
    // bytes.
    let payload = mw
        .limit_payload
        .as_ref()
        .unwrap_or_else(|| panic!("{env}: limit_payload block missing"));
    assert!(
        matches!(payload.body_limit, DefaultBodyLimitKind::Limit(64_000)),
        "{env}: limit_payload.body_limit is {:?}, agreed 64kb",
        payload.body_limit
    );

    let remote_ip = mw
        .remote_ip
        .as_ref()
        .unwrap_or_else(|| panic!("{env}: remote_ip block missing"));
    assert!(remote_ip.enable, "{env}: remote_ip disabled");

    // The reverse proxy compresses in front of the app; Loco's welcome page
    // is never wanted. Its block must be there and off: without it Loco
    // switches the page on everywhere but production.
    assert!(
        mw.compression.as_ref().is_none_or(|c| !c.enable),
        "{env}: compression must stay off"
    );
    assert!(
        mw.fallback.as_ref().is_some_and(|f| !f.enable),
        "{env}: a `fallback:` block with `enable: false` is required"
    );

    let settings = Settings::from_config(&config)
        .unwrap_or_else(|e| panic!("{env}: settings block rejected: {e}"));
    assert!(settings.rate_limit.enable, "{env}: rate limiting disabled");
    // An upload's own limit (src/middleware/timeout.rs): 110 s, under the
    // upload form's 115 s in the browser.
    assert_eq!(
        settings.uploads.upload_seconds, 110,
        "{env}: uploads.upload_seconds"
    );
    let browser: serde_json::Value =
        serde_json::from_str(app::views::layout::UPLOAD_CONFIG).expect("JSON");
    assert_eq!(browser["timeout"], 115_000, "the upload form's own wait");
    let csp = &settings.security.content_security_policy;
    // The whole policy: one for every deployed config and the browser
    // tests', the reload socket added locally.
    assert_eq!(*csp, page_csp(&env), "{env}: the page CSP");
    // Deny by default; every resource kind the page uses is listed on purpose.
    assert!(
        csp.starts_with("default-src 'none';"),
        "{env}: CSP must deny by default"
    );
    for directive in [
        "script-src 'self'",
        "style-src 'self'",
        "img-src 'self'",
        "font-src 'self'",
        "manifest-src 'self'",
        "connect-src 'self'",
        "base-uri 'self'",
        "form-action 'self'",
    ] {
        assert!(csp.contains(directive), "{env}: CSP lacks `{directive}`");
    }
    assert!(
        csp.contains("'wasm-unsafe-eval'"),
        "{env}: CSP must allow the islands bundle"
    );
    assert!(
        csp.contains("frame-ancestors 'none'"),
        "{env}: CSP must forbid framing"
    );
    // No frame of anyone's: in the apps Tauri checks a call against the
    // webview's own address, the top page's, never a frame's (tauri 2.12.5,
    // `webview/mod.rs`), so a framed page would reach the app's plugins.
    // `default-src 'none'` keeps every frame out while no directive lets one in.
    for directive in ["frame-src", "child-src"] {
        assert!(
            !csp.contains(directive),
            "{env}: CSP names `{directive}`, which would let a framed page reach the app's plugins"
        );
    }
    assert!(!csp.contains("unsafe-inline"), "{env}: CSP allows inline");
    // With the quotes: `'wasm-unsafe-eval'` contains the same words and stays.
    // `'unsafe-eval'` would let a library that reads attributes (full
    // Alpine, htmx's `hx-on`) turn injected HTML into any JavaScript.
    for (which, policy) in [("page", csp.as_str()), ("fallback", FALLBACK_CSP)] {
        assert!(
            !policy.contains("'unsafe-eval'"),
            "{env}: the {which} CSP allows eval"
        );
    }
}

#[rstest]
#[case::development(Environment::Development, "no-cache", "target/site")]
#[case::e2e(e2e(), "no-cache", "target/e2e/site")]
#[case::dev_server(dev_server(), "public, max-age=60", "site")]
#[case::staging(staging(), "public, max-age=60", "site")]
#[case::production(Environment::Production, "public, max-age=31536000, immutable", "site")]
fn static_files_are_served_with_the_agreed_cache_policy(
    #[case] env: Environment,
    #[case] cache_control: &str,
    #[case] path: &str,
) {
    let config = load(&env);
    let assets = config
        .server
        .middlewares
        .static_assets
        .as_ref()
        .unwrap_or_else(|| panic!("{env}: static block missing"));
    assert!(assets.enable, "{env}: static disabled");
    assert_eq!(
        assets.folder.uri, "/",
        "{env}: static must be the router fallback"
    );
    assert_eq!(assets.folder.path, Path::new(path), "{env}: static folder");
    let value = assets
        .cache_control
        .as_deref()
        .unwrap_or_else(|| panic!("{env}: static.cache_control missing"));
    assert_eq!(value, cache_control, "{env}: static.cache_control");
    // Loco replaces an invalid value with a one-year default without a word.
    HeaderValue::from_str(value)
        .unwrap_or_else(|e| panic!("{env}: cache_control is not a valid header: {e}"));
}

/// A stop outlasts the longest upload and the wait for the work after the
/// answer (`after::WITHIN`), each unit's `TimeoutStopSec` in its deploy
/// doc; the mails go after the answer, in a task that stop waits for.
#[rstest]
#[case::dev_server(dev_server(), "docs/dev-server.md")]
#[case::staging(staging(), "docs/staging.md")]
#[case::production(Environment::Production, "docs/production.md")]
#[case::e2e(e2e(), "")]
fn a_stop_waits_for_the_work_after_the_answer(#[case] env: Environment, #[case] doc: &str) {
    let config = load(&env);
    assert_eq!(
        config.workers.mode,
        WorkerMode::BackgroundAsync,
        "{env}: workers.mode"
    );
    if doc.is_empty() {
        return;
    }
    let settings = Settings::from_config(&config).expect("settings");
    let stop: u64 = set_in(doc, "TimeoutStopSec=")
        .parse()
        .unwrap_or_else(|e| panic!("{doc}: TimeoutStopSec: {e}"));
    let needed = settings.uploads.upload_seconds + app::after::WITHIN.as_secs();
    assert!(
        stop > needed,
        "{doc}: TimeoutStopSec={stop}, not above the longest upload and the wait after ({needed} s)"
    );
}

#[rstest]
#[case::dev_server(dev_server())]
#[case::staging(staging())]
#[case::production(Environment::Production)]
fn deployed_environments_key_on_the_proxy_header(#[case] env: Environment) {
    let config = load(&env);
    let mw = &config.server.middlewares;
    let remote_ip = mw.remote_ip.as_ref().expect("remote_ip block");
    assert!(
        matches!(remote_ip.source, ClientIpSource::CfConnectingIp),
        "{env}: the visitor IP comes from the proxy's CF-Connecting-IP header"
    );
    let assets = mw.static_assets.as_ref().expect("static block");
    assert!(
        assets.must_exist,
        "{env}: a deploy without site/ must refuse to boot"
    );
    let settings = Settings::from_config(&config).expect("settings");
    assert_eq!(settings.rate_limit.burst, 120, "{env}: agreed burst");
    assert_eq!(settings.rate_limit.per_second, 1, "{env}: agreed refill");
    // The auth forms' own bucket: ten posts at once, then one every 30 s.
    assert_eq!(
        settings.rate_limit.auth.burst, 10,
        "{env}: agreed auth burst"
    );
    assert_eq!(
        settings.rate_limit.auth.per_second, 30,
        "{env}: agreed auth refill"
    );
    assert!(
        !settings.security.content_security_policy.contains("ws://"),
        "{env}: the live-reload socket is local only"
    );
}

#[rstest]
#[case::development(Environment::Development)]
// `case::test` would make rstest drop the function without a warning.
#[case::test_env(Environment::Test)]
fn local_environments_key_on_the_peer_and_allow_live_reload(#[case] env: Environment) {
    let config = load(&env);
    let remote_ip = config
        .server
        .middlewares
        .remote_ip
        .as_ref()
        .expect("remote_ip block");
    assert!(
        matches!(remote_ip.source, ClientIpSource::ConnectInfo),
        "{env}: no proxy locally, the TCP peer is the visitor"
    );
    let settings = Settings::from_config(&config).expect("settings");
    let port = reload_port();
    let csp = &settings.security.content_security_policy;
    assert!(
        csp.contains(&format!("ws://localhost:{port} ws://127.0.0.1:{port};")),
        "{env}: CSP must allow the cargo-leptos reload socket on `reload-port` {port} (Cargo.toml): {csp}"
    );
}

/// The watch loop's live-reload port, `reload-port` in Cargo.toml's
/// `[package.metadata.leptos]`, read where it is set, so the CSP above
/// follows it and a change made in one place alone fails.
fn reload_port() -> u16 {
    leptos_setting("reload-port")
        .parse()
        .expect("reload-port in Cargo.toml's [package.metadata.leptos]")
}

/// A `key = value` of Cargo.toml's `[package.metadata.leptos]`, its quotes
/// dropped.
fn leptos_setting(key: &str) -> String {
    let manifest =
        std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml"))
            .expect("Cargo.toml");
    let prefix = format!("{key} = ");
    manifest
        .lines()
        .find_map(|line| line.trim().strip_prefix(prefix.as_str()))
        .map(|value| value.trim().trim_matches('"').to_string())
        .unwrap_or_else(|| panic!("{key} in Cargo.toml's [package.metadata.leptos]"))
}

/// No config carries a JWT key, nor asks for `JWT_SECRET`: the site signs
/// in with cookie sessions, and Loco's auth API, the one reader of the key,
/// is unmounted (src/app.rs). A key in a config would be a secret to keep
/// and rotate that opens nothing, and a committed one would sign tokens
/// for anyone once the API came back (docs/security.md, the review of
/// 2026-10-31).
#[rstest]
#[case::development(Environment::Development)]
#[case::test_env(Environment::Test)]
#[case::e2e(e2e())]
#[case::dev_server(dev_server())]
#[case::staging(staging())]
#[case::production(Environment::Production)]
fn no_config_carries_a_jwt_key(#[case] env: Environment) {
    assert!(load(&env).auth.is_none(), "{env}: an `auth:` block");
    let config = std::fs::read_to_string(config_path(&env)).expect("the config");
    assert!(
        !required_variables(&config).contains(&"JWT_SECRET".to_owned()),
        "{env}: config/{env}.yaml asks for JWT_SECRET"
    );
}

/// A deployed copy listens on loopback alone, behind Caddy, even from a unit
/// that lost its `BINDING` line, and never wipes its database at a start
/// (docs/security.md; `test.yaml` truncates on purpose).
#[rstest]
#[case::dev_server(dev_server())]
#[case::staging(staging())]
#[case::production(Environment::Production)]
fn a_deployed_server_listens_on_loopback_and_keeps_its_database(#[case] env: Environment) {
    let config: Config = serde_yaml::from_str(&render_defaults(&env))
        .unwrap_or_else(|e| panic!("{}: not a Loco config: {e}", config_path(&env).display()));
    assert_eq!(config.server.binding, "127.0.0.1", "{env}");
    assert!(!config.database.dangerously_truncate, "{env}");
    assert!(!config.database.dangerously_recreate, "{env}");
}

/// Each server's port is its environment's in the project's block of ten
/// (production X0, staging X1, the dev-server X2; docs/decisions.md), and
/// its deploy doc's loopback rule closes that block to all but root and
/// Caddy ("The app's ports on loopback").
#[test]
fn each_server_takes_its_port_in_the_block_the_loopback_rule_closes() {
    let mut block = None;
    for (digit, path) in [
        (0, "docs/production.md"),
        (1, "docs/staging.md"),
        (2, "docs/dev-server.md"),
    ] {
        let text = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{path}: {e}"));
        let port: u16 = text
            .lines()
            .find_map(|line| line.trim().strip_prefix("Environment=PORT="))
            .and_then(|port| port.trim().parse().ok())
            .unwrap_or_else(|| panic!("{path}: no `Environment=PORT=`"));
        assert_eq!(
            port % 10,
            digit,
            "{path}: {port} is not its environment's port"
        );
        let first = *block.get_or_insert(port - digit);
        assert_eq!(
            port - digit,
            first,
            "{path}: {port} outside the block {first}"
        );
        // The rule file's own line, not the counting table's.
        let rule = format!(
            "oif \"lo\" tcp dport {first}-{} meta skuid != {{ root, caddy }} counter reject",
            first + 9
        );
        assert!(
            text.contains(&rule),
            "{path}: the loopback rule doesn't close `{rule}`"
        );
    }
}

/// The block's ports in one order: the watch loop's `site-addr` X0 (where
/// Loco listens by default), each server its digit, a release tried
/// locally X3, the live reload X9, the block's last, never a server's, so
/// no two copies of the template, each in its own block, collide.
#[test]
fn the_servers_ports_and_the_reload_are_in_one_order() {
    let site_addr = leptos_setting("site-addr");
    let local: u16 = site_addr
        .rsplit_once(':')
        .and_then(|(_, port)| port.parse().ok())
        .unwrap_or_else(|| panic!("site-addr {site_addr}: no port"));
    assert_eq!(local % 10, 0, "site-addr {local} is not its block's first");
    let mut ports = vec![("site-addr", local)];
    for (path, prefix) in [
        ("docs/production.md", "Environment=PORT="),
        ("docs/staging.md", "Environment=PORT="),
        ("docs/dev-server.md", "Environment=PORT="),
        (
            "docs/production.md",
            "LEPTOS_SITE_ROOT=target/site-release PORT=",
        ),
    ] {
        let text = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{path}: {e}"));
        let port = text
            .lines()
            .find_map(|line| line.split_once(prefix).map(|(_, rest)| rest))
            .and_then(|rest| rest.split_whitespace().next())
            .and_then(|port| port.parse().ok())
            .unwrap_or_else(|| panic!("{path}: no `{prefix}`"));
        ports.push((path, port));
    }
    let digits: Vec<i32> = ports
        .iter()
        .map(|(_, port)| i32::from(*port) - i32::from(local))
        .collect();
    assert_eq!(
        digits,
        [0, 0, 1, 2, 3],
        "the block from {local} out of order: {ports:?}"
    );
    let reload = reload_port();
    assert_eq!(
        reload,
        local + 9,
        "reload-port {reload} is not the block's last"
    );
    assert!(
        ports.iter().all(|(_, port)| *port != reload),
        "reload-port {reload} is a server's: {ports:?}"
    );
}

/// SQLite's PRAGMAs are Loco's, the same on every connection of the pool
/// (WAL, `synchronous` NORMAL, the busy timeout, foreign keys on;
/// docs/architecture.md): no environment overrides them or runs SQL of its
/// own at the start.
#[rstest]
#[case::development(Environment::Development)]
#[case::test(Environment::Test)]
#[case::e2e(e2e())]
#[case::dev_server(dev_server())]
#[case::staging(staging())]
#[case::production(Environment::Production)]
fn the_sqlite_pragmas_are_locos_everywhere(#[case] env: Environment) {
    let database = load(&env).database;
    assert!(
        database.sqlite.pragmas.is_empty(),
        "{env}: PRAGMAs overridden"
    );
    assert_eq!(database.run_on_start, None, "{env}: SQL run at the start");
}

/// The browser tests key on the peer like development, refuse to start
/// without the site they test, have a bucket a whole run fits in, and build
/// once, so no live-reload socket.
#[test]
fn the_browser_tests_run_locally_against_their_own_build() {
    let config = load(&e2e());
    let mw = &config.server.middlewares;
    let remote_ip = mw.remote_ip.as_ref().expect("remote_ip block");
    assert!(
        matches!(remote_ip.source, ClientIpSource::ConnectInfo),
        "e2e: no proxy locally, the TCP peer is the visitor"
    );
    let assets = mw.static_assets.as_ref().expect("static block");
    assert!(assets.must_exist, "e2e: a run without its site must refuse");
    let settings = Settings::from_config(&config).expect("settings");
    assert!(
        settings.rate_limit.burst >= 10_000,
        "e2e: a whole run fits in the bucket"
    );
    assert_eq!(
        settings.rate_limit.auth.burst, 30,
        "e2e: the forms' bucket a person's; only the scan raises it (E2E_AUTH_BURST)"
    );
    assert!(
        !settings.security.content_security_policy.contains("ws://"),
        "e2e: no live-reload socket"
    );
    let raw = std::fs::read_to_string(config_path(&e2e())).expect("e2e.yaml");
    assert!(
        !raw.contains(r#"name="DATABASE_URL""#),
        "e2e: never the shell's DATABASE_URL"
    );
    // Its own site by default, nothing set: the lanes' first port, above
    // the block's 5150 to 5159, so never the watch loop's or the reload's;
    // its host that port's; its database a lane's file under target/e2e,
    // never development's.
    let defaults: Config = serde_yaml::from_str(&render_defaults(&e2e())).expect("e2e");
    assert_eq!(defaults.server.port, 5160, "e2e: the lanes' first port");
    assert_eq!(defaults.server.binding, "localhost", "e2e: binding");
    assert_eq!(
        defaults.server.host, "http://localhost:5160",
        "e2e: host on its own port"
    );
    assert_eq!(
        defaults.database.uri, "sqlite://target/e2e/chrome/app_e2e.sqlite?mode=rwc",
        "e2e: a lane's own database file"
    );
}

/// The timeouts in order, each answered before the one waiting on it: a
/// mail's send (`SEND_LIMIT`) inside the request's 15 s, the request
/// inside htmx's own wait (`defaultTimeout`, the vendored file's unless
/// `HTMX_CONFIG` sets it), an upload's 110 s on the server inside its
/// form's 115 s, and that inside the reference CDN's 125 s origin limit
/// (docs/architecture.md). Out of order, the browser gives up first and the
/// person sees nothing of the server's answer.
#[rstest]
#[case::development(Environment::Development)]
#[case::test_env(Environment::Test)]
#[case::e2e(e2e())]
#[case::dev_server(dev_server())]
#[case::staging(staging())]
#[case::production(Environment::Production)]
fn the_timeouts_are_in_order(#[case] env: Environment) {
    let config = load(&env);
    let request = config
        .server
        .middlewares
        .timeout_request
        .as_ref()
        .unwrap_or_else(|| panic!("{env}: timeout_request block missing"))
        .timeout;
    let mail = u64::try_from(app::mailers::auth::SEND_LIMIT.as_millis()).expect("ms");
    assert!(
        mail < request,
        "{env}: a mail's {mail} ms, the request's {request} ms"
    );

    let htmx: serde_json::Value =
        serde_json::from_str(app::views::layout::HTMX_CONFIG).expect("htmx's config");
    let vendored = std::fs::read_dir("public/vendor")
        .expect("public/vendor")
        .flatten()
        .map(|entry| entry.path())
        .find(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.starts_with("htmx-") && name.ends_with(".min.js"))
        })
        .and_then(|path| std::fs::read_to_string(path).ok())
        .expect("the vendored htmx");
    let wait = htmx["defaultTimeout"].as_f64().unwrap_or_else(|| {
        vendored
            .split_once("defaultTimeout:")
            .and_then(|(_, rest)| rest.split(',').next())
            .and_then(|value| value.parse().ok())
            .expect("htmx's own defaultTimeout")
    });
    let request_ms = f64::from(u32::try_from(request).expect("a request's ms"));
    assert!(
        request_ms < wait,
        "{env}: the request's {request} ms, htmx's wait {wait} ms"
    );

    let settings = Settings::from_config(&config).expect("settings");
    let upload = settings.uploads.upload_seconds * 1000;
    let form: serde_json::Value =
        serde_json::from_str(app::views::layout::UPLOAD_CONFIG).expect("JSON");
    let form = form["timeout"].as_u64().expect("the upload form's wait");
    assert!(
        upload < form && form < 125_000,
        "{env}: an upload's {upload} ms, its form's {form} ms, the CDN's 125 000 ms"
    );
}

/// Development and the browser tests' site listen on this Mac alone and
/// never wipe their database: beside them `config/test.yaml` truncates and
/// recreates on purpose, so a database block copied from it would empty
/// development's (as an islands app on this stack holds both).
#[rstest]
#[case::development(Environment::Development)]
#[case::e2e(e2e())]
fn a_local_site_listens_locally_and_keeps_its_database(#[case] env: Environment) {
    let config: Config = serde_yaml::from_str(&render_defaults(&env))
        .unwrap_or_else(|e| panic!("{}: not a Loco config: {e}", config_path(&env).display()));
    assert_eq!(config.server.binding, "localhost", "{env}");
    assert!(!config.database.dangerously_truncate, "{env}");
    assert!(!config.database.dangerously_recreate, "{env}");
}

/// Every environment runs its migrations at its start, the servers with
/// `DB_AUTO_MIGRATE` unset: no deploy doc runs a migrate step, so a false
/// default would boot a binary without its new tables.
#[rstest]
#[case::development(Environment::Development)]
#[case::test_env(Environment::Test)]
#[case::e2e(e2e())]
#[case::dev_server(dev_server())]
#[case::staging(staging())]
#[case::production(Environment::Production)]
fn every_environment_migrates_at_its_start(#[case] env: Environment) {
    let config: Config = serde_yaml::from_str(&render_defaults(&env))
        .unwrap_or_else(|e| panic!("{}: not a Loco config: {e}", config_path(&env).display()));
    assert!(config.database.auto_migrate, "{env}: auto_migrate");
}

/// A deployed server mails over TLS (`STARTTLS`, or implicit on 465) and
/// logs no SQL by default; staging and production log at info, the dev
/// server's debug its own test's. `secure: false` or `DB_LOGGING=true` as a
/// default would pass every boot check: the transport builds for every
/// mode, cleartext too.
#[rstest]
#[case::dev_server(dev_server())]
#[case::staging(staging())]
#[case::production(Environment::Production)]
fn a_deployed_server_mails_over_tls_and_logs_no_sql(#[case] env: Environment) {
    let config: Config = serde_yaml::from_str(&render_defaults(&env))
        .unwrap_or_else(|e| panic!("{}: not a Loco config: {e}", config_path(&env).display()));
    let smtp = config
        .mailer
        .as_ref()
        .and_then(|mailer| mailer.smtp.as_ref())
        .unwrap_or_else(|| panic!("{env}: no SMTP block"));
    assert!(smtp.enable, "{env}: SMTP off");
    assert_ne!(
        smtp.tls_mode(),
        MailerTls::None,
        "{env}: mail sent in cleartext"
    );
    assert!(!config.database.enable_logging, "{env}: SQL logged");
    if env != dev_server() {
        assert_eq!(
            format!("{:?}", config.logger.level),
            "Info",
            "{env}: log level"
        );
    }
}

#[test]
fn only_the_online_test_copies_hide_from_search_engines() {
    for env in [
        Environment::Development,
        Environment::Test,
        e2e(),
        dev_server(),
        staging(),
        Environment::Production,
    ] {
        let config = load(&env);
        let overrides = config
            .server
            .middlewares
            .secure_headers
            .as_ref()
            .and_then(|h| h.overrides.as_ref())
            .expect("overrides");
        let robots = overrides.get("X-Robots-Tag").map(String::as_str);
        if env == staging() || env == dev_server() {
            assert_eq!(
                robots,
                Some("noindex, nofollow"),
                "{env} must not be indexed"
            );
        } else {
            assert_eq!(
                robots, None,
                "{env}: only staging and dev-server send X-Robots-Tag"
            );
        }
    }
}

/// The nightly restart (src/maintenance.rs) must be off wherever nothing
/// would restart the process: locally, and in the test harness. At 3:00 in
/// the configured zone, UTC in the template, each deployer's to set (the
/// maintainer's call, 2026-12-09): the zone held as its value in every env.
#[rstest]
#[case::development(Environment::Development, false)]
#[case::test_env(Environment::Test, false)]
#[case::e2e(e2e(), false)]
#[case::dev_server(dev_server(), true)]
#[case::staging(staging(), true)]
#[case::production(Environment::Production, true)]
fn nightly_restart_runs_only_when_deployed(#[case] env: Environment, #[case] enabled: bool) {
    let settings = Settings::from_config(&load(&env)).expect("settings");
    assert_eq!(
        settings.nightly_restart.enable, enabled,
        "{env}: nightly_restart.enable"
    );
    assert_eq!(settings.nightly_restart.hour, 3, "{env}: agreed hour");
    assert_eq!(
        settings.nightly_restart.zone,
        chrono_tz::Tz::UTC,
        "{env}: the template's zone"
    );
}

/// The static-file limit (src/controllers/not_found.rs): on where the files
/// are cached and seldom asked for again, off locally, where the dev loop
/// rechecks every file on every view, and in the test harness, which serves
/// none. Generous where it is on: a page loads about ten files.
#[rstest]
#[case::development(Environment::Development, false)]
#[case::test_env(Environment::Test, false)]
#[case::e2e(e2e(), false)]
#[case::dev_server(dev_server(), true)]
#[case::staging(staging(), true)]
#[case::production(Environment::Production, true)]
fn static_files_are_limited_only_when_deployed(#[case] env: Environment, #[case] enabled: bool) {
    let files = Settings::from_config(&load(&env))
        .expect("settings")
        .file_rate_limit;
    assert_eq!(files.enable, enabled, "{env}: file_rate_limit.enable");
    if enabled {
        assert_eq!(files.burst, 300, "{env}: agreed burst");
        assert_eq!(files.per_millisecond, 100, "{env}: agreed refill");
    }
}

/// Every mail the app sends names its sender (`settings.mail.from`,
/// src/mailers/auth.rs): Loco's own default is `System <system@example.com>`,
/// which most SMTP services refuse. Deployed environments read it from
/// `MAILER_FROM`, which the placeholder table stands in for here. The name
/// on it is the app's (`APP_NAME`), so a rename shows in every config.
#[rstest]
#[case::development(Environment::Development, "<noreply@example.com>")]
#[case::test_env(Environment::Test, "<noreply@example.com>")]
#[case::e2e(e2e(), "<noreply@example.com>")]
#[case::dev_server(dev_server(), "<canary@example.test>")]
#[case::staging(staging(), "<canary@example.test>")]
#[case::production(Environment::Production, "<canary@example.test>")]
fn every_environment_names_the_mail_sender(#[case] env: Environment, #[case] address: &str) {
    let settings = Settings::from_config(&load(&env)).expect("settings");
    assert_eq!(
        settings.mail.from,
        format!("{APP_NAME} {address}"),
        "{env}: settings.mail.from"
    );
}

/// The request tests count on this: twenty requests pass, the next is a 429.
/// Large enough that the auth tests (sign up, verify, sign in, then the
/// post under test) never trip it. The auth forms' own bucket takes
/// production's numbers: ten posts pass, the eleventh is a 429 while the
/// site-wide bucket still has tokens.
#[test]
fn test_environment_has_the_burst_the_request_tests_expect() {
    let settings = Settings::from_config(&load(&Environment::Test)).expect("settings");
    assert_eq!(settings.rate_limit.burst, 20);
    assert_eq!(settings.rate_limit.per_second, 1);
    assert_eq!(settings.rate_limit.auth.burst, 10);
    assert_eq!(settings.rate_limit.auth.per_second, 30);
}

/// The sign-in's bucket (the auth forms', `rate_limit.auth`) and its
/// second step's code's (`rate_limit.second_step`), each its own, by value in
/// every env: ten passwords at once, then one every 30 s; ten codes at
/// once, two sign-ins' tries, then one a minute. Development and the
/// browser tests are generous (as an islands app on this stack pins them,
/// 2026-12-09).
#[rstest]
#[case::development(Environment::Development, (30, 1), (30, 1))]
#[case::test_env(Environment::Test, (10, 30), (10, 60))]
#[case::staging(staging(), (10, 30), (10, 60))]
#[case::dev_server(dev_server(), (10, 30), (10, 60))]
#[case::production(Environment::Production, (10, 30), (10, 60))]
#[case::e2e(e2e(), (30, 1), (30, 1))]
fn the_sign_in_and_its_code_have_their_own_buckets(
    #[case] env: Environment,
    #[case] auth: (u32, u64),
    #[case] code: (u32, u64),
) {
    let limits = Settings::from_config(&load(&env))
        .expect("settings")
        .rate_limit;
    assert_eq!(
        (limits.auth.burst, limits.auth.per_second),
        auth,
        "{env}: rate_limit.auth (burst, per_second)"
    );
    assert_eq!(
        (limits.second_step.burst, limits.second_step.per_second),
        code,
        "{env}: rate_limit.second_step (burst, per_second)"
    );
}

/// The site's one mail bucket (`rate_limit.mail`), by value in every env:
/// a hundred mails to unverified addresses at once, then one a minute;
/// development and the browser tests one a second.
#[rstest]
#[case::development(Environment::Development, (100, 1))]
#[case::test_env(Environment::Test, (100, 60))]
#[case::staging(staging(), (100, 60))]
#[case::dev_server(dev_server(), (100, 60))]
#[case::production(Environment::Production, (100, 60))]
#[case::e2e(e2e(), (100, 1))]
fn the_sites_mail_has_one_bucket(#[case] env: Environment, #[case] mail: (u32, u64)) {
    let limits = Settings::from_config(&load(&env))
        .expect("settings")
        .rate_limit;
    assert_eq!(
        (limits.mail.burst, limits.mail.per_second),
        mail,
        "{env}: rate_limit.mail (burst, per_second)"
    );
}

/// The app's start page (src-tauri/offline/start.js) asks `SITE` for
/// `/up`, which the app's CSP allows only to `connect-src`
/// (src-tauri/tauri.conf.json): one address in two places. Apart, the start
/// page's check is refused and the app waits on it for good. The page loads
/// its script from the file, which the CSP's `script-src 'self'` allows.
#[test]
fn the_apps_start_page_may_ask_its_site() {
    let page = std::fs::read_to_string("src-tauri/offline/index.html").expect("the start page");
    assert!(
        page.contains("<script src=\"start.js\"></script>") && !page.contains("<script>"),
        "the start page runs its script from start.js alone"
    );
    let script =
        std::fs::read_to_string("src-tauri/offline/start.js").expect("the start page's script");
    let site = script
        .split_once("const SITE = \"")
        .and_then(|(_, rest)| rest.split_once('"'))
        .map(|(site, _)| site)
        .expect("`const SITE = \"…\"` in the start page's script");
    let conf: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string("src-tauri/tauri.conf.json").expect("tauri.conf.json"),
    )
    .expect("tauri.conf.json as JSON");
    let csp = conf["app"]["security"]["csp"]
        .as_str()
        .expect("the app's CSP");
    let connect: Vec<&str> = csp
        .split(';')
        .map(str::trim)
        .find_map(|directive| directive.strip_prefix("connect-src "))
        .expect("`connect-src` in the app's CSP")
        .split_whitespace()
        .collect();
    assert_eq!(
        connect,
        [site],
        "`connect-src` in tauri.conf.json must be the start page's `SITE`, alone"
    );
    // The rest whole: its own script and style alone, nothing else. The
    // lanes swap only the site, so an `'unsafe-inline'` added here, or
    // `default-src 'none'` dropped, would pass every one of them.
    let directives: Vec<&str> = csp.split(';').map(str::trim).collect();
    assert_eq!(
        directives,
        [
            "default-src 'none'",
            format!("connect-src {site}").as_str(),
            "script-src 'self'",
            "style-src 'self'",
        ],
        "the app's CSP, directive by directive"
    );
}

/// The browser tests' open files raised before a lane starts a process, and
/// the adb server started again under that limit only where no device is
/// on it: chromedriver's connections to an adb server a shell
/// at 256 had started broke Android lanes mid-way (e2e/run.sh's top).
#[test]
fn every_lane_raises_its_open_files_and_adb_starts_under_them() {
    let read = |path: &str| std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{path}: {e}"));
    let run_sh = read("e2e/run.sh");
    let lines: Vec<&str> = run_sh.lines().collect();
    let raised = lines
        .iter()
        .position(|line| line.starts_with("ulimit -n "))
        .expect("run.sh raises no open-files limit");
    // A command at a line's start, never a word in a message or comment;
    // the site's library sourced counts as its first, its build being one.
    let first_process = lines
        .iter()
        .position(|line| {
            let line = line.trim_start();
            line.starts_with("\"$adb\"")
                || line.starts_with("cargo ")
                || line.starts_with("source ")
        })
        .expect("run.sh starts no process");
    assert!(
        raised < first_process,
        "run.sh raises the open-files limit only at line {}, after a process at {}",
        raised + 1,
        first_process + 1
    );
    let restart = lines
        .iter()
        .position(|line| line.contains("kill-server"))
        .expect("run.sh never starts the adb server again under the limit");
    assert!(
        lines[restart.saturating_sub(4)..restart]
            .iter()
            .any(|line| line.contains("devices") && line.contains("(device|offline|unauthorized)")),
        "run.sh kills the adb server without checking that no device is on it"
    );
    assert!(
        read("src-tauri/devices.sh")
            .lines()
            .any(|line| line.starts_with("ulimit -n ")),
        "devices.sh starts an adb server at the shell's 256 files"
    );
}

/// Every value `key` holds in `file` (the repo's), within `[section]`, or
/// before any section where `section` is `None`: `key = value` or
/// `key=value`, comments (`#`, `;`) and other sections skipped.
fn settings_in(file: &str, section: Option<&str>, key: &str) -> Vec<String> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(file);
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{file}: {e}"));
    let mut current = None;
    let mut found = Vec::new();
    for line in text.lines().map(str::trim) {
        if line.is_empty() || line.starts_with('#') || line.starts_with(';') {
            continue;
        }
        if let Some(name) = line
            .strip_prefix('[')
            .and_then(|rest| rest.strip_suffix(']'))
        {
            current = Some(name.trim().to_string());
            continue;
        }
        if current.as_deref() != section {
            continue;
        }
        if let Some((name, value)) = line.split_once('=')
            && name.trim() == key
        {
            found.push(value.trim().to_string());
        }
    }
    found
}

/// A release is taken only once it is two weeks old, held by the tools
/// themselves (docs/prerequisites.md, Updates): cargo's resolver by
/// `.cargo/config.toml`, npm's by `.npmrc`. Each read by its value, once,
/// in its place: a line commented out, moved to another section, set
/// twice or to another age fails (the maintainer's call, 2026-12-09).
#[test]
fn both_two_week_rules_hold() {
    assert_eq!(
        settings_in(
            ".cargo/config.toml",
            Some("registry"),
            "global-min-publish-age"
        ),
        ["\"14 days\""],
        "cargo's two weeks, [registry] in .cargo/config.toml"
    );
    assert_eq!(
        settings_in(".npmrc", None, "min-release-age"),
        ["14"],
        "npm's two weeks, .npmrc"
    );
}
