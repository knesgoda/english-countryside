# Wild animals named and found again (Section 47; T-34 G2, SYS-12/17/18/21/22/24, GP-096)

Fixture t34-wildlife v1 (T-19's hamlet, seed 0xec340001). Build: ec_headless 0.1.0 (87ea14e, release, linux x86_64). Wall time 679.11ms.

23 of 23 checks pass.

- PASS Animals live where the ground has room for them: Wildlife on: 5 foxes at 1 earth, 8 badgers at 1 sett, 12 hedgehogs, 3 roe deer; room for 1 fox earths, 1 badger setts, 12 hedgehogs, 3 roe deer; every home on ground its kind can use and clear of buildings: true
- PASS Two foxes, a hedgehog, a badger and a roe deer are named as they are first seen out: roe deer ANI-0025 "Willow" at Day 2 17:00; hedgehog ANI-0020 "Bramble" at Day 2 18:45; first fox ANI-0000 "Bramble" at Day 2 19:00; badger ANI-0005 "Old Grey" at Day 2 19:00; second fox ANI-0001 "Rusty" at Day 2 19:20
- PASS Two animals share a name; renaming one keeps its number and leaves the other's name alone: Bramble (ANI-0000) renamed Ember; Ember is Some(AnimalId(0)) after the rename; the hedgehog is still called Bramble; renames: Bramble -> Ember
- PASS Naming is refused with a reason where it cannot be done: an animal that never lived here: there is no animal numbered ANI-99999; an empty name: a name cannot be empty; a name of 41 letters: a name can be at most 40 letters; an animal asleep in its home at 1 pm: ANI-0006 is in its sett out of sight; stop following one not in the journal: badger ANI-0006 is not in the journal; forget one not in the journal: ANI-0006 is not in the journal; take the animals off the map: wild animals live here now: they cannot be taken off the map
- PASS Followed through a night across gardens, fields, cover and districts: 841 minutes of 5 followed animals; seen in: in a field, in a garden, in cover, on a street, on open ground; 121 district crossings (250 m districts)
- PASS Never through a building, never faster than its kind can go: inside a building: never; jumps: none; fastest each: ANI-0000 2.0 m/s (pace 2.0), ANI-0001 2.0 m/s (pace 2.0), ANI-0005 1.0 m/s (pace 1.0), ANI-0020 0.4 m/s (pace 0.4), ANI-0025 1.2 m/s (pace 1.2)
- PASS The three levels of detail agree every minute (position, status, district counts): 841 samples, no disagreement
- PASS Out of sight, an animal says why and where it was last seen, never a made-up place: 1238 followed-animal minutes out of sight (in a home or beyond the map edge); statuses giving a place: none
- PASS The journal's last sighting is the last minute the animal was out: ANI-0025: journal Day 3 07:52:00 / last look out Day 3 07:51:00; ANI-0020: journal Day 3 06:16:00 / last look out Day 3 06:15:00; ANI-0000: journal Day 3 06:51:00 / last look out Day 3 06:50:00; ANI-0005: journal Day 3 06:06:00 / last look out Day 3 06:05:00; ANI-0001: journal Day 3 06:43:00 / last look out Day 3 06:42:00 (the journal's moment is exact; the watch looked once a minute, so it falls within the minute after the last look that found the animal out)
- PASS Saved while followed animals were out of sight, loaded, and found again the next night: saved Day 3 21:35:00: out of sight then: ANI-0025 lying up in cover since Day 3 21:33 (cannot be seen); last seen Day 3 21:33 at (-256 m, -187 m); same save and hash after loading: true; next night at 23:00 the loaded world agrees: true (ANI-0025 lying up in cover since Day 4 21:37 (cannot be seen); last seen Day 4 21:37 at (-256 m, -187 m); ANI-0020 out in a garden at (56 m, 29 m), 23 m from Cottage path; ANI-0000 out in cover at (-451 m, 241 m); ANI-0005 out in cover at (372 m, -76 m); ANI-0001 out in cover at (-473 m, -323 m))
- PASS Stop following and follow again: the name and the animal stay as they were: Old Grey (badger ANI-0005) no longer followed (still in the journal); in the journal while not followed: Some((false, "Old Grey")); Old Grey (badger ANI-0005) followed again; after: Some((true, "Old Grey")); the badger itself unchanged: true
- PASS Forgotten, the animal lives on; named again later, no old name comes back: Bramble (hedgehog ANI-0020) taken out of the journal (the animal itself is untouched); in the journal: false; the hedgehog itself unchanged and alive: true; journal search for Bramble: []; later: Some("ANI-0020 Prickles: a hedgehog (ANI-0020), in the journal and followed at Day 5 21:10")
- PASS A cottage over a hedgehog's nest: it moves home and nobody walks through the building: hedgehog ANI-0014 out at 01:00; its nest at (-120 m, 20 m) built over by a cottage: built Cottage 7; levy £14,163.84 paid to the parish by the builder (parish now £2,999,163.84); its new nest (58 m, 23 m); where it was at the moment of building Some("(-178 m, 38 m)") = after Some("(-178 m, 38 m)"); rounds still crossing a building: none; at 11:00 it is at (58 m, 23 m) (its new nest)
- PASS Young are born with new numbers, cannot be named before they come out, and can after: refused: Some("ANI-0030 is a kid still in its lying-up place: nobody has seen it yet"); named: Some("ANI-0030 (roe deer) at Day 8 20:10:00: Pip: a roe deer (ANI-0030), in the journal and followed"); young followed: ANI-0031, ANI-0032, ANI-0033, ANI-0034, ANI-0035, ANI-0036, ANI-0037, ANI-0038
- PASS A followed hedgehog hibernates and says so: ANI-0020 hibernating in its nest since Day 22 07:28 (cannot be seen); last seen Day 22 07:28 at (-94 m, -39 m), 39 m from Road 4
- PASS A followed animal dies or leaves: archived with its true fate and last sighting: ANI-0000 died (natural causes) on day 12 at (-359 m, 55 m), aged 2 years 11 days; last seen Day 12 04:47 at (-359 m, 55 m); ANI-0001 died (natural causes) on day 34 at (-359 m, 55 m), aged 3 years 17 days; last seen Day 34 05:01 at (-359 m, 55 m); ANI-0020 died (natural causes) on day 44 at (-94 m, -39 m), 39 m from Road 4, aged 5 years 3 days; last seen Day 44 06:02 at (-94 m, -39 m), 39 m from Road 4; ANI-0030 left the map by the south edge at Day 34 19:27 (left to find a territory of its own); last seen Day 34 19:27 at (157 m, -392 m); ANI-0031 left the map by the south edge at Day 34 19:28 (left to find a territory of its own); last seen Day 34 19:28 at (157 m, -392 m); ANI-0032 left the map by the south edge at Day 34 19:24 (left to find a territory of its own); last seen Day 34 19:24 at (157 m, -392 m); ANI-0033 died (natural causes) on day 22 at (-256 m, -187 m), aged 14 days; last seen Day 22 08:59 at (-256 m, -187 m); ANI-0034 left the map by the south edge at Day 34 19:33 (left to find a territory of its own); last seen Day 34 19:33 at (-256 m, -392 m); ANI-0035 left the map by the south edge at Day 13 21:39 (left to find a territory of its own); last seen Day 13 21:39 at (-215 m, -392 m); ANI-0036 left the map by the south edge at Day 13 21:02 (left to find a territory of its own); last seen Day 13 21:02 at (-215 m, -392 m); ANI-0037 left the map by the south edge at Day 13 21:46 (left to find a territory of its own); last seen Day 13 21:46 at (-215 m, -392 m); ANI-0038 left the map by the south edge at Day 13 21:41 (left to find a territory of its own); last seen Day 13 21:41 at (-215 m, -392 m)
- PASS Numbers are never used twice: those born later have new ones: Some((AnimalId(0), AnimalId(57), AnimalId(59))) (the animal gone, the highest number then, one born after)
- PASS Every animal is accounted for: foxes: 13 came (settled, born or arrived) - 7 died - 0 left = 6 = 6 on the map; badgers: 11 came (settled, born or arrived) - 1 died - 0 left = 10 = 10 on the map; hedgehogs: 59 came (settled, born or arrived) - 10 died - 40 left = 9 = 9 on the map; roe deer: 13 came (settled, born or arrived) - 3 died - 4 left = 6 = 6 on the map
- PASS Notes, when asked for, are about journal animals only (none in the twin): 18 notes, e.g. Day 8 12:00 Willow (roe deer ANI-0025): gave birth to 2 kids in its lying-up place (ANI-0033, ANI-0034) / Day 12 12:00 Ember (fox ANI-0000): died (natural causes) / Day 14 12:00 hedgehog ANI-0035: left the map by the south edge at Day 13 21:39 (left to find a territory of its own) / Day 14 12:00 hedgehog ANI-0036: left the map by the south edge at Day 13 21:02 (left to find a territory of its own)
- PASS No behaviour change: the twin with no journal agrees on everything else: after the followed night (Day 3 12:00:01): same; after save and load (Day 4 23:00:00): same; after the cottage (Day 5 11:00:00): same; at the end (Day 46 14:00:00): same; the wildlife chunk, byte for byte, at the end: same
- PASS No broken rules at the end: none
- PASS The journal and the animals cost little to keep: journal 3396 bytes for 14 animals (242 bytes each); animals 53226 bytes for 97 on record; a day costs 5.0 ms with wildlife, 1.4 ms without (this machine, release build)
- PASS Older saves load with no animals; worlds without them save no wildlife chunks: v9 save: true; plain hamlet save has no chunk: true

## On the map

At the start: 5 foxes, 8 badgers, 12 hedgehogs, 3 roe deer. At the end (day 44): 6 foxes, 10 badgers, 9 hedgehogs, 6 roe deer. Over the run: 28 settled, 61 born, 8 came in, 21 died, 46 left.

## The followed night

| animal | out / beyond the edge / at home (minutes) | km | seen in | districts | crossings |
|---|---|---|---|---|---|
| ANI-0025 | 224 / 0 / 617 | 1.0 | in a field | 2 | 9 |
| ANI-0020 | 692 / 0 / 149 | 1.4 | in a garden, in cover, on a street, on open ground | 4 | 13 |
| ANI-0000 | 699 / 15 / 127 | 9.3 | in a field, in a garden, in cover | 13 | 44 |
| ANI-0005 | 669 / 0 / 172 | 3.8 | in a field, in cover | 8 | 21 |
| ANI-0001 | 683 / 0 / 158 | 8.1 | in a field, in a garden, in cover, on open ground | 13 | 34 |

## The journal's notes (latest)

- Day 44 12:00 Prickles (hedgehog ANI-0020): died (natural causes)
- Day 35 12:00 roe deer ANI-0034: left the map by the south edge at Day 34 19:33 (left to find a territory of its own)
- Day 35 12:00 roe deer ANI-0032: left the map by the south edge at Day 34 19:24 (left to find a territory of its own)
- Day 35 12:00 roe deer ANI-0031: left the map by the south edge at Day 34 19:28 (left to find a territory of its own)
- Day 35 12:00 Pip (roe deer ANI-0030): left the map by the south edge at Day 34 19:27 (left to find a territory of its own)
- Day 34 12:00 Willow (roe deer ANI-0025): gave birth to 2 kids in its lying-up place (ANI-0068, ANI-0069)
- Day 34 12:00 Rusty (fox ANI-0001): died (natural causes)
- Day 31 12:00 Prickles (hedgehog ANI-0020): seen again after 8 days out of sight
- Day 30 12:00 Prickles (hedgehog ANI-0020): has woken from hibernation
- Day 30 12:00 Rusty (fox ANI-0001): gave birth to 5 cubs in its earth (ANI-0062, ANI-0063, ANI-0064, ANI-0065, ANI-0066)
- Day 22 12:00 Prickles (hedgehog ANI-0020): has gone into hibernation in its nest
- Day 22 12:00 roe deer ANI-0033: died (natural causes)

## Archived

- [archived] Ember fox (ANI-0000): died (natural causes) on day 12 at (-359 m, 55 m), aged 2 years 11 days; last seen Day 12 04:47 at (-359 m, 55 m)
- [archived] Rusty fox (ANI-0001): died (natural causes) on day 34 at (-359 m, 55 m), aged 3 years 17 days; last seen Day 34 05:01 at (-359 m, 55 m)
- [archived] Prickles hedgehog (ANI-0020): died (natural causes) on day 44 at (-94 m, -39 m), 39 m from Road 4, aged 5 years 3 days; last seen Day 44 06:02 at (-94 m, -39 m), 39 m from Road 4
- [archived] Pip roe deer (ANI-0030): left the map by the south edge at Day 34 19:27 (left to find a territory of its own); last seen Day 34 19:27 at (157 m, -392 m)
- [archived] unnamed roe deer (ANI-0031): left the map by the south edge at Day 34 19:28 (left to find a territory of its own); last seen Day 34 19:28 at (157 m, -392 m)
- [archived] unnamed roe deer (ANI-0032): left the map by the south edge at Day 34 19:24 (left to find a territory of its own); last seen Day 34 19:24 at (157 m, -392 m)
- [archived] unnamed roe deer (ANI-0033): died (natural causes) on day 22 at (-256 m, -187 m), aged 14 days; last seen Day 22 08:59 at (-256 m, -187 m)
- [archived] unnamed roe deer (ANI-0034): left the map by the south edge at Day 34 19:33 (left to find a territory of its own); last seen Day 34 19:33 at (-256 m, -392 m)
- [archived] unnamed hedgehog (ANI-0035): left the map by the south edge at Day 13 21:39 (left to find a territory of its own); last seen Day 13 21:39 at (-215 m, -392 m)
- [archived] unnamed hedgehog (ANI-0036): left the map by the south edge at Day 13 21:02 (left to find a territory of its own); last seen Day 13 21:02 at (-215 m, -392 m)
- [archived] unnamed hedgehog (ANI-0037): left the map by the south edge at Day 13 21:46 (left to find a territory of its own); last seen Day 13 21:46 at (-215 m, -392 m)
- [archived] unnamed hedgehog (ANI-0038): left the map by the south edge at Day 13 21:41 (left to find a territory of its own); last seen Day 13 21:41 at (-215 m, -392 m)

## Lately on the map

- Day 46 12:00 ANI-0096 a sow coming in from beyond the map tonight by the south edge
- Day 46 12:00 ANI-0066 is leaving the map tonight by the west edge: no room here
- Day 46 12:00 ANI-0064 is leaving the map tonight by the west edge: no room here
- Day 45 12:00 ANI-0095 a sow coming in from beyond the map tonight by the west edge
- Day 45 12:00 ANI-0074 died (natural causes)
- Day 45 12:00 ANI-0028 died (natural causes)
- Day 44 12:00 ANI-0094 a vixen coming in from beyond the map tonight by the north edge
- Day 44 12:00 ANI-0020 died (natural causes)
- Day 44 12:00 ANI-0017 died (natural causes)
- Day 44 12:00 ANI-0093 left the map by the north edge at Day 43 20:40 (left to find a territory of its own)
- Day 44 12:00 ANI-0092 left the map by the north edge at Day 43 20:32 (left to find a territory of its own)
- Day 44 12:00 ANI-0091 left the map by the north edge at Day 43 20:20 (left to find a territory of its own)

Run it: `cargo run --release -p ec_headless -- wildlife`.
