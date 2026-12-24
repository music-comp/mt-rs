set -euo pipefail
bin=$1
cat > orbits.txt <<'ORBITS'
Q777
Q786
Q686
Q776
Q787
Q786
Q686
Q786
Q777
ORBITS
"$bin/orbit_progression" --input orbits.txt --root-pitch C3 --export-midi return.mid > return.txt
"$bin/harmonize_melody" --export-midi melody.mid > melody.txt
"$bin/harmonize_melody" --sort=functional --export-midi functional.mid > functional.txt
for f in return melody functional;do test -s "$f.mid"; done
