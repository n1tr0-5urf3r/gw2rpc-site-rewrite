#!/usr/bin/env bash
# Checks the site before it is deployed. The deployment deletes everything on the server that
# is not in site/, so a missing file would break the clients right away.
set -uo pipefail
cd "$(dirname "$0")/../site"
errors=0
fail() { echo "ERROR: $*" >&2; errors=$((errors + 1)); }

# Used by GW2RPC clients, raid announcements, the button on Discord and the README on GitHub.
required=(
  data/live-maps.json api/v2/registry.json api/v2/build.json api/v2/support.json copy-paste/index.html
  static/img/logo.png static/img/announce_example.png static/img/professions/commander_tag.png
  static/img/showcases/n1tr0_{1,2,3}.png
)
for file in "${required[@]}"; do [ -s "$file" ] || fail "$file is missing"; done

for file in api/v2/*.json data/*.json; do
  perl -MJSON::PP -0777 -ne 'decode_json($_)' "$file" 2>/dev/null || fail "$file is not valid JSON"
done

# Every specialization needs an icon for raid announcements and one for the status builder.
while read -r spec; do
  [ -s "static/img/professions/prof_$spec.png" ] || fail "raid announcer icon for $spec is missing"
  [ -s "static/art/prof_$spec.webp" ] || fail "status builder icon for $spec is missing"
done < <(perl -MJSON::PP -0777 -ne '$r = decode_json($_); print "$_\n" for grep { $_ ne "jadebot" }
  map { s/ //gr } map { lc } values %{$r->{professions}}, values %{$r->{elitespecs}}' api/v2/registry.json | tr -d '\r')

# Every encounter needs an image for the status builder.
while read -r image; do [ -s "static/art/$image.webp" ] || fail "image for $image is missing, run tools/update-art.sh"; done \
  < <(perl -MJSON::PP -0777 -ne '$r = decode_json($_); print "$_->{id}\n" for map { @$_ } values %{$r->{raids}};
    for (map { @{$_->{bosses} || []} } @{$r->{fractals}}) { my $n = lc $_->{name}; $n =~ s/[. ]/_/g; print "$n\n" }' api/v2/registry.json | tr -d '\r')

for page in $(find . -name '*.html'); do
  # Required by https://www.arena.net/en/legal/content-terms-of-use
  grep -q '© ArenaNet LLC. All rights reserved. NCSOFT' "$page" || fail "$page lacks the ArenaNet notice"
  grep -q '<title>.*unofficial site.*</title>' "$page" || fail "$page is not labelled as unofficial in its title"

  for link in $(grep -oE '(href|src)="[^"]*"' "$page" | cut -d'"' -f2 | grep -E '^[/#]' | sort -u); do
    path="${link%%#*}" anchor=""
    [[ "$link" == *#* ]] && anchor="${link#*#}"
    target="$page"
    [ -n "$path" ] && target=".$path"
    [ -d "$target" ] && target="${target%/}/index.html"
    [ -s "$target" ] || { fail "$page links to $link, which does not exist"; continue; }
    [ -z "$anchor" ] || grep -q "id=\"$anchor\"" "$target" || fail "$page links to $link, but there is no such section"
  done
done

for anchor in usage faq changelog; do grep -q "id=\"$anchor\"" index.html || fail "the old link #$anchor no longer works"; done

[ "$errors" -eq 0 ] && echo "All checks passed." || { echo "$errors problem(s) found." >&2; exit 1; }
