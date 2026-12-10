# G11-4 — complete exercise
set -eu
mt oth geodesic-distribution
mt oth geodesic-distribution --from 'C,G,D,A' --format json > cgda-profile.json
mt oth geodesic-distribution --from-pcs '0,2,6,8' --format md
