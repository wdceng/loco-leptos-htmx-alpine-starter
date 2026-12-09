# Security scans

The site scanned from outside, as an attacker's tools would, apart from the browser tests (`e2e/`). Docker for these scanners alone; their images and templates in [docs/prerequisites.md](../docs/prerequisites.md), The security scan.

The scan, about 45 min once built (ZAP's attacks half an hour at most); prints ZAP's alerts, Nuclei's findings, the routes that answered and our forged posts' answers:

```bash
security/scan.sh
```

| File | What it is |
|---|---|
| `scan.sh` | a throwaway site on 5181, started as a browser lane's (`e2e/lib/site.sh`), an admin made and signed in, then ZAP's plan and Nuclei against it, then our own forged posts |
| `zap.yaml` | ZAP's plan (its Automation Framework): signed in as the admin, the paths that would end the session left out, the signed-out pages and their forms sent first (a signed-in visitor's `/login` links none), the classic spider and a browser's, the passive rules, the active scan's attacks (default policy, 30 min at most); each rule decided with its reason, FAIL what the site must never answer, a false positive where an alert is false, IGNORE where it is true and decided |
| `advisories.mjs` | the advisories at every suite run, no scan: `cargo audit` over the three locks and npm's against `.claude/deps.md`'s accepted list (`docs/testing.md`, Advisories; run by `ci/run.sh`) |
| `nuclei.yaml` | Nuclei's options (`-config`): the HTTP templates alone, no update check, no interactsh, the dos and fuzz tags and the templates' own default list out, a 20 s timeout, each template left out with its reason; signed out |

- **The sign-in:** the admin signed up through the form and made an admin in the database, as the browser tests make theirs (`user:create` sends its mail from a job its process ends before), then signed in as a person is: the welcome mail's link pressed, the password, the mailed code, each mail read from the run's Mailpit. ZAP puts its `session` cookie on every request (`ZAP_AUTH_HEADER`).
- **Reports in `target/security/`:** `zap.html`, `zap.json`, `zap-summary.json`, `nuclei.jsonl`, Nuclei's errors (`nuclei-errors.jsonl`), the scanners' output (`zap.txt`, `nuclei.txt`), ZAP's own log (`zap.log`), the admin's making (`seed.log`), and the site's `server.log`, a line a request (tower-http's, at debug), from which the run prints the routes that answered.
- **The run fails** where a scanner wrote no report, where ZAP's plan failed or met a rule it FAILs or a High, where the admin's session ended before ZAP did, where Nuclei skipped the site as unresponsive (a busy Mac: run it on a quiet one), or where the site answered any request with a 5xx. The rest is read by a person and checked in the code and the config: real, decided (with its reason), or noise. A real one is a task of its own.
- **Our forged posts are a verdict:** five POSTs to `/forgot` a browser could send, from another site (its `Origin`, `Sec-Fetch-Site: cross-site`, `same-site`) refused with a 403 and logged, from our own page let through; any other answer fails the run.
- **The site's bucket and the forms' own raised** for the run (`E2E_RATE_BURST`, `E2E_AUTH_BURST`, `config/e2e.yaml`), past what the attacks send, so the forms are attacked, not answered with a 429; their limit itself is tested by `tests/requests/rate_limit.rs`.
- **Versions:** ZAP 2.17.0, Nuclei v3.11.1, each by its digest, templates v10.5.2, pinned in `scan.sh` and docs/prerequisites.md by the two-week rule.
- **Not scanned yet:** a member's pages signed in as one (the admin's are the same pages), TLS (the site here is plain HTTP on 127.0.0.1).
