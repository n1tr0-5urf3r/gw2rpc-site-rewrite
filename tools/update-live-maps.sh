#!/usr/bin/env bash
# Writes the maps on which players can share their position: open world and cities only.
# Used by both the map page and the position service. Pushing a change also builds a new image of the service.
set -euo pipefail
cd "$(dirname "$0")/../site"

curl -fsS "https://api.guildwars2.com/v2/maps?ids=all&lang=en" | perl -MJSON::PP -0777 -ne '
  # Marked as public by the API, but guild halls, story steps or event instances.
  my %excluded = map { $_ => 1 } 335, 1095, 1147, 1150, 1158, 1215, 1326, 1571;
  # Real open world maps whose default floor is not the surface of Tyria.
  my %included = map { $_ => 1 } 1165, 1465;

  my %maps;
  for my $map (@{decode_json($_)}) {
    next if $map->{type} ne "Public" || ($map->{continent_id} // 0) != 1 || $map->{name} =~ /^$|\(Public\)$/;
    next if $excluded{$map->{id}} || ($map->{default_floor} != 1 && !$included{$map->{id}});
    $maps{$map->{id}} = { name => $map->{name}, rect => [map { @$_ } @{$map->{continent_rect}}] };
  }
  die "Too few maps, is the API complete?\n" if keys %maps < 60;
  print "{\n", join(",\n", map { "  \"$_\": " . JSON::PP->new->canonical->utf8->encode($maps{$_}) } sort { $a <=> $b } keys %maps), "\n}\n";
' > data/live-maps.json.new
mv data/live-maps.json.new data/live-maps.json
