#!/bin/zsh
# The whole session: each part in one order and then in the reverse. A part that couldn't run is tried again twice.
cd ${0:a:h}; rm -f results/*.csv
for order in "gpui rune rattle blood" "blood rattle rune gpui"; do
  for part in open type resize launch memory; do
    for try in 1 2 3; do
      ./measure.sh $part ${=order} > results/.part 2> results/.why && ! grep -q '^#' results/.part && { cat results/.part >> results/$part.csv; echo "$(date +%T) $part ok ($order)"; break }
      echo "$(date +%T) $part try $try: $(cat results/.why; grep '^#' results/.part)"; sleep 60
    done
  done
done
