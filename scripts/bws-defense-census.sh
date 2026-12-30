#!/bin/sh
# Re-render the BWS 2017 Part VI census (docs/defensive-system.md §3): bid each
# case of scripts/bws-defense-census.tsv on both arms, american() (the net
# floor) and american_instinct() (the ladder), and print one TSV row per case:
#
#   id  auction  hand  bws  net-call  net-source  ladder-call  ladder-source  match
#
# `source` is `book` (an authored node answered), `floor` (the floor did), or
# `fallback` (a guarded fallback table did).  `match` is `both`, `net`,
# `ladder` or `none`, against the `bws` column.  A debug build is enough (about
# a second a probe); it is light, so it may run beside the queue.
#
#   scripts/bws-defense-census.sh > /tmp/census.tsv
#   scripts/bws-defense-census.sh 'A10|A11' # only the ids matching this regex
set -eu
cd "$(dirname "$0")/.."
cargo build --quiet --example probe-decision
probe=target/debug/examples/probe-decision

one() { # $1 = floor ("" or instinct), $2 = hand, $3 = auction, $4 = vul
    PROBE_FLOOR=$1 "$probe" "$2" "$3" "$4" 2>&1 | awk '
        /^provenance:/ {
            src = "book"
            if ($0 ~ /fallback: Some/) src = ($0 ~ /depth: 0,/) ? "floor" : "fallback"
            getline; call = $1
            if ($0 ~ /\(floor \/ no rule\)/) src = "floor"
            print call "\t" src; found = 1; exit
        }
        END { if (!found) print "ERROR\t-" }'
}

grep -v '^#' scripts/bws-defense-census.tsv | grep -E "^(${1:-.*})	" | while IFS="$(printf '\t')" read -r id vul auction hand bws note; do
    cards=$(printf %s "$hand" | tr -d . | wc -c)
    [ "$cards" -eq 13 ] || { echo "$id: $hand has $cards cards" >&2; exit 1; }
    net=$(one "" "$hand" "$auction" "$vul")
    ladder=$(one instinct "$hand" "$auction" "$vul")
    ok() { # does call $1 satisfy $bws?
        case $bws in
            '!P') [ "$1" != P ] ;;
            *) printf '%s\n' "$bws" | tr / '\n' | grep -qxF -- "$1" ;;
        esac
    }
    n=${net%%	*}; l=${ladder%%	*}
    if ok "$n" && ok "$l"; then m=both; elif ok "$n"; then m=net; elif ok "$l"; then m=ladder; else m=none; fi
    printf '%s\t%s\t%s\t%s\t%s\t%s\t%s\n' "$id" "$auction" "$hand" "$bws" "$net" "$ladder" "$m"
done
