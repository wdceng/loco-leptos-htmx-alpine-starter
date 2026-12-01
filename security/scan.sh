#!/usr/bin/env bash
# The site scanned, as a visitor's browser never would, by two scanners in
# Docker (the maintainer's go, 2026-12-01; security/README.md; as an
# islands app on this stack scans its own):
#
#   security/scan.sh
#
# A throwaway site, built, started and stopped as every browser lane's
# (e2e/lib/site.sh), on 5181 with its Mailpit on 1121 and 8121, past the
# lanes' ports, its files in target/security/, bound on 127.0.0.1, where
# Docker reaches it at host.docker.internal (`localhost` is [::1] alone on
# the Mac, which Docker never reaches). Then ZAP's baseline, its spiders
# (the classic and a browser's) and passive rules, no attack, under
# security/zap-rules.tsv, and Nuclei's templates under security/nuclei.yaml,
# one after the other; their reports in target/security/ (zap.html,
# zap.json, nuclei.jsonl), read by a person. The run fails where a scanner
# wrote no report, where ZAP met a rule the rules file FAILs or failed
# itself (its exit 1 or 3; a warning's 2 is off, -I), and where Nuclei
# skipped the site. Then our own forged posts, each with the answer it must
# get, failing the run on any other. E2E_BUILT=1 skips the build, a lane's
# way.

if ((BASH_VERSINFO[0] < 4)); then
  echo "security/scan.sh needs bash 4 or newer (Homebrew's), not $BASH_VERSION: run it from a login shell (zsh -l)" >&2
  exit 2
fi
set -euo pipefail

root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root"
# shellcheck source=e2e/lib/site.sh
source "$root/e2e/lib/site.sh"

# The scanners at the versions docs/prerequisites.md pins, each by its
# digest too, since a tag is rebuilt in place (ZAP's monthly), and the
# templates at their tag.
zap_image=ghcr.io/zaproxy/zaproxy:2.17.0@sha256:9624669db72f54d86c4b46a7064518bd9bf79d8c61a4c31befa9923489f328af
nuclei_image=projectdiscovery/nuclei:v3.11.1@sha256:582d5546902e67052097cb2d07296c642d50a1afc5e44623cb038845df9a32eb
templates=${E2E_NUCLEI_TEMPLATES:-$HOME/nuclei-templates-v10.5.2}

site=5181 smtp=1121 web=8121
lane="$root/target/security"
target="http://host.docker.internal:$site"

for image in "$zap_image" "$nuclei_image"; do
  if ! docker image inspect "$image" >/dev/null 2>&1; then
    echo "no $image in Docker (docs/prerequisites.md, The security scan)" >&2
    exit 1
  fi
done
if [[ ! -d $templates ]]; then
  echo "no Nuclei templates at $templates (docs/prerequisites.md, The security scan)" >&2
  exit 1
fi

mkdir -p "$lane"
export E2E_BINDING=127.0.0.1
# A line a request in the site's log, its route, status and time
# (tower-http's at debug), the rest at the lanes' info: what the scanners
# reached, counted from server.log.
export RUST_LOG=info,tower_http=debug
ports_free "$site" "$smtp" "$web"
if [[ -z ${E2E_BUILT:-} ]]; then
  build
fi
# ZAP's container kept after its run for its log and its URLs, then gone.
zap_box="starter-scan-zap-$$"
trap 'docker rm -f "$zap_box" >/dev/null 2>&1 || true; stop_site' EXIT
start_site
wait_up

# The site from inside a container, or the scanners would scan nothing.
if ! docker run --rm --entrypoint sh "$nuclei_image" -c "wget -qO- -T 10 $target/up" >/dev/null 2>&1; then
  echo "Docker does not reach $target" >&2
  exit 1
fi
echo "the site up on $target"

rm -f "$lane"/zap.html "$lane"/zap.json "$lane"/zap.log "$lane"/zap-urls.json "$lane"/nuclei.jsonl "$lane"/nuclei-errors.jsonl
# The rules read from the folder ZAP works in; three minutes of the
# classic spider, then a browser's (-j, the client spider, for htmx's and
# Alpine's links), then the passive rules; `-I`, a warning no failure.
cp security/zap-rules.tsv "$lane/zap-rules.tsv"
zap_exit=0
docker run --name "$zap_box" -v "$lane:/zap/wrk:rw" "$zap_image" \
  zap-baseline.py -t "$target" -c zap-rules.tsv -j -m 3 -r zap.html -J zap.json -I >"$lane/zap.txt" 2>&1 || zap_exit=$?
docker cp "$zap_box:/home/zap/.ZAP/zap.log" "$lane/zap.log" >/dev/null 2>&1 || echo "ZAP's log not kept" >&2
docker cp "$zap_box:/home/zap/zap_out.json" "$lane/zap-urls.json" >/dev/null 2>&1 || echo "ZAP's URLs not kept" >&2
docker rm -f "$zap_box" >/dev/null 2>&1 || true
docker run --rm -v "$templates:/templates:ro" -v "$root/security:/security:ro" -v "$lane:/out" "$nuclei_image" \
  -u "$target" -t /templates -config /security/nuclei.yaml -j -or -o /out/nuclei.jsonl -nc \
  -elog /out/nuclei-errors.jsonl \
  >"$lane/nuclei.txt" 2>&1 || true

failed=0
echo
if [[ -s $lane/zap.json ]]; then
  echo "ZAP's alerts, the rules' IGNORE and false positives left out (target/security/zap.html):"
  python3 -I -c '
import json, sys
names = {"0": "Informational", "1": "Low", "2": "Medium", "3": "High"}
ignored = {line.split("\t")[0] for line in open(sys.argv[2]) if line[:1].isdigit() and "\tIGNORE\t" in line}
for site in json.load(open(sys.argv[1])).get("site", []):
    for alert in site.get("alerts", []):
        if alert.get("pluginid") not in ignored and alert.get("confidence") != "0":
            print("  ", names.get(alert.get("riskcode"), "?") + ":", alert.get("name"), "[" + str(alert.get("pluginid")) + "]", "(" + str(alert.get("count")) + ")")
' "$lane/zap.json" security/zap-rules.tsv
else
  echo "ZAP wrote no report: target/security/zap.txt" >&2
  failed=1
fi
case $zap_exit in
  0) ;;
  1)
    echo "ZAP met a rule zap-rules.tsv FAILs: its FAIL lines in target/security/zap.txt" >&2
    failed=1
    ;;
  *)
    echo "ZAP failed (exit $zap_exit): target/security/zap.txt, zap.log" >&2
    failed=1
    ;;
esac
if [[ -f $lane/nuclei.jsonl ]]; then
  # Our site's findings alone: some templates probe the Mac's other
  # ports, where another project's site may answer.
  python3 -I -c '
import json, sys
ours, elsewhere = [], 0
for line in open(sys.argv[1]):
    found = json.loads(line)
    if ":" + sys.argv[2] in (found.get("matched-at") or "") or found.get("port") == sys.argv[2]:
        ours.append(found)
    else:
        elsewhere += 1
print("Nuclei'\''s findings on the site (target/security/nuclei.jsonl):", len(ours), "(" + str(elsewhere) + " on other ports, not ours)")
for found in ours:
    print("  ", str(found.get("info", {}).get("severity")) + ":", found.get("template-id"), found.get("matched-at"))
' "$lane/nuclei.jsonl" "$site"
else
  echo "Nuclei wrote no report: target/security/nuclei.txt" >&2
  failed=1
fi
# A site Nuclei stopped asking after its timeouts was not scanned, whatever
# it found before: its zero is no verdict (an islands app on this stack,
# 2026-12-01: a scan beside a suite skipped the site after a minute and
# reported none). Our site's own address alone: its templates probe other
# ports, which it skips as closed every run.
if grep -qF "Skipped host.docker.internal:$site from target list as found unresponsive" "$lane/nuclei.txt" 2>/dev/null; then
  echo "Nuclei skipped the site as unresponsive, its checks cut short: run it again on a quiet Mac (target/security/nuclei.txt)" >&2
  failed=1
fi

# Our own forged posts, which neither scanner sends: a browser's post from
# another site refused (403, logged), one from our own page let through
# (src/middleware/cross_site.rs, tower-http's CsrfLayer). To the forgotten
# password's form, which needs no sign-in; an empty body, so a post let
# through mails nobody.
own="http://127.0.0.1:$site"
refusals=0
logged_before=$(grep -cF "cross-site post refused" "$lane/server.log" || true)
post() {
  local want=$1 what=$2 got
  shift 2
  got=$(curl -s -o /dev/null -w '%{http_code}' -X POST -d '' "$@" "$own/forgot")
  if [[ $want == refused ]]; then
    refusals=$((refusals + 1))
  fi
  if [[ $want == refused && $got == 403 ]] || [[ $want == passed && $got != 403 && $got != 000 ]]; then
    echo "   $want: $what ($got)"
  else
    echo "   not $want: $what ($got)" >&2
    failed=1
  fi
}
echo "Our forged posts to /forgot:"
post refused "an old browser's from another site, by its Origin" -H "Origin: https://another.example"
post refused "a browser's from another site" -H "Sec-Fetch-Site: cross-site" -H "Origin: https://another.example"
post refused "a browser's from a sibling subdomain" -H "Sec-Fetch-Site: same-site"
post passed "an old browser's from our own page, by its Origin" -H "Origin: $own"
post passed "a browser's from our own page" -H "Sec-Fetch-Site: same-origin" -H "Origin: $own"
# Each refusal the layer's, its line in the site's log, a second at most.
logged=0
for _ in 1 2 3 4 5; do
  logged=$(($(grep -cF "cross-site post refused" "$lane/server.log" || true) - logged_before))
  ((logged >= refusals)) && break
  sleep 0.2
done
if ((logged != refusals)); then
  echo "the site's log has $logged refusals of $refusals (target/security/server.log)" >&2
  failed=1
fi
exit "$failed"
