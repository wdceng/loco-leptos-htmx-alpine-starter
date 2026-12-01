# Security scans

The site scanned from outside, as an attacker's tools would, apart from the browser tests (`e2e/`). Docker for these scanners alone; their images and templates in [docs/prerequisites.md](../docs/prerequisites.md), The security scan.

The scan, about 10 min once built; prints ZAP's alerts, Nuclei's findings and our forged posts' answers:

```bash
security/scan.sh
```

| File | What it is |
|---|---|
| `scan.sh` | a throwaway site on 5181, started as a browser lane's (`e2e/lib/site.sh`), then ZAP's baseline (the classic spider, then a browser's, and the passive rules) and Nuclei against it, then our own forged posts |
| `zap-rules.tsv` | ZAP's rules (`-c`): each decided with its reason, FAIL what the site must never answer, OUTOFSCOPE where an alert is false, IGNORE where it is true and decided |
| `nuclei.yaml` | Nuclei's options (`-config`): the HTTP templates alone, no update check, no interactsh, the dos and fuzz tags and the templates' own default list out, a 20 s timeout, each template left out with its reason |

- **Reports in `target/security/`:** `zap.html`, `zap.json`, `nuclei.jsonl`, Nuclei's errors (`nuclei-errors.jsonl`), the scanners' output (`zap.txt`, `nuclei.txt`), ZAP's own log and the URLs its spiders found (`zap.log`, `zap-urls.json`), and the site's `server.log`, a line a request (tower-http's, at debug).
- **The run fails** where a scanner wrote no report, where ZAP met a rule `zap-rules.tsv` FAILs or failed itself, or where Nuclei skipped the site as unresponsive (a busy Mac: run it on a quiet one). The rest is read by a person and checked in the code and the config: real, decided (with its reason), or noise. A real one is a task of its own.
- **Our forged posts are a verdict:** five POSTs to `/forgot` a browser could send, from another site (its `Origin`, `Sec-Fetch-Site: cross-site`, `same-site`) refused with a 403 and logged, from our own page let through; any other answer fails the run.
- **Versions:** ZAP 2.17.0, Nuclei v3.11.1, each by its digest, templates v10.5.2, pinned in `scan.sh` and docs/prerequisites.md by the two-week rule.
- **Not scanned yet:** the signed-in pages, ZAP's active scan, TLS (the site here is plain HTTP on 127.0.0.1).
