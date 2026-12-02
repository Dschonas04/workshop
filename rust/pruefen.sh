#!/usr/bin/env bash
# ================================================================
#  Prüfer für den Rust-Workshop.
#
#    ./pruefen.sh            alle Level
#    ./pruefen.sh 3          nur Level 3
#    ./pruefen.sh abschluss  die Abschlussaufgabe
#    ./pruefen.sh --loesung  prüft die Musterlösungen
#
#  Geprüft wird mit cargo test. Bei --loesung kommen cargo clippy
#  (Warnungen sind Fehler) und ein Abgleich dazu, dass die Tests der
#  Musterlösungen dieselben sind wie die der Übungen.
# ================================================================
set -uo pipefail
cd "$(dirname "$0")"

GRUEN=$'\e[32m'; ROT=$'\e[31m'; FETT=$'\e[1m'; AUS=$'\e[0m'
[ -t 1 ] || { GRUEN=""; ROT=""; FETT=""; AUS=""; }

command -v cargo >/dev/null || { printf 'cargo fehlt. Installieren: https://rustup.rs\n'; exit 1; }

welche="${1:-alle}"
loesung=0
case "$welche" in
  --loesung) loesung=1; pakete=(loesung_level1 loesung_level2 loesung_level3 loesung_level4 loesung_abschluss) ;;
  alle) pakete=(uebung_level1 uebung_level2 uebung_level3 uebung_level4 uebung_abschluss) ;;
  1|2|3|4) pakete=("uebung_level$welche") ;;
  abschluss) pakete=(uebung_abschluss) ;;
  *) printf 'Kein Level %s.\n' "$welche"; exit 1 ;;
esac

fehler=0
if [ "$loesung" = 1 ]; then
  for paar in level1_grundlagen:level1 level2_typen:level2 level3_traits:level3 level4_nebenlaeufigkeit:level4 abschluss:abschluss; do
    uebung="${paar%%:*}"; ziel="Loesungen/${paar##*:}"
    if ! diff <(sed 's/^use uebung_/use loesung_/' "$uebung/tests/pruefung.rs") "$ziel/tests/pruefung.rs" >/dev/null; then
      printf '%sTests in %s weichen von %s ab.%s\n' "$ROT" "$ziel" "$uebung" "$AUS"; fehler=1
    fi
  done
fi

args=(); for p in "${pakete[@]}"; do args+=(-p "$p"); done
printf '%scargo test %s%s\n\n' "$FETT" "${args[*]}" "$AUS"
cargo test --quiet "${args[@]}" || fehler=1

if [ "$loesung" = 1 ]; then
  printf '\n%scargo clippy%s\n' "$FETT" "$AUS"
  cargo clippy --quiet "${args[@]}" --all-targets -- -D warnings || fehler=1
fi

if [ "$fehler" = 0 ]; then
  printf '\n%s%sAlles grün.%s\n' "$FETT" "$GRUEN" "$AUS"
else
  printf '\n%s%sNoch nicht. Die Meldungen oben sagen, welcher Test was erwartet hat.%s\n' "$FETT" "$ROT" "$AUS"
  exit 1
fi
