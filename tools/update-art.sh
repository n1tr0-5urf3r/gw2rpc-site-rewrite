#!/usr/bin/env bash
# Fetches small copies of all images of the GW2RPC Discord application, and the names of the
# maps among them. Run it after adding images to the Discord application.
# Large backgrounds are only fetched for the names given as arguments, e.g.: update-art.sh deimos 1330
set -euo pipefail
cd "$(dirname "$0")/../site"

app=385475290614464513
assets="$(curl -fsS "https://discord.com/api/v10/oauth2/applications/$app/assets" \
  | perl -MJSON::PP -0777 -ne 'my %a; $a{$_->{name}} = $_->{id} for @{decode_json($_)}; print "$_ $a{$_}\n" for sort keys %a')"

fetch() { curl -fsS --retry 2 -o "$1" "https://cdn.discordapp.com/app-assets/$app/$2.webp?size=$3"; }
export -f fetch; export app

mkdir -p static/art/large
echo "$assets" | xargs -P 12 -L 1 bash -c 'fetch "static/art/$0.webp" "$1" 256'
for name in "$@"; do fetch "static/art/large/$name.webp" "$(echo "$assets" | awk -v n="$name" '$1 == n { print $2 }')" 1024; done

ids="$(echo "$assets" | awk '$1 ~ /^[0-9]+$/ { print $1 }' | paste -sd, -)"
curl -fsS "https://api.guildwars2.com/v2/maps?ids=$ids&lang=en" \
  | perl -MJSON::PP -0777 -ne 'my %m = map { $_->{id} => $_->{name} } @{decode_json($_)}; print JSON::PP->new->canonical->pretty->utf8->encode(\%m)' > data/maps.json
