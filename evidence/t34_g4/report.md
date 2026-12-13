# T-34 at G4: wild animals at every distance, with their names

Build ec_headless 0.1.0 (5d9786f, release, linux x86_64); seed 0xec340001; 709.95ms. `cargo run --release -p ec_headless -- t34g4`. Section 47's hamlet with wildlife on; six animals named on the first evening, three followed; the next night watched every minute from four eyes, and what each draws of the animals (`ec_placeholder_view::wildview`) checked against the world.

**14 of 14 checks pass.**

- **PASS** Six animals named as each is first seen out, three kept followed, two hedgehogs both Bramble: roe deer ANI-0025 as Willow at Day 2 17:00:00; hedgehog ANI-0020 as Bramble at Day 2 18:45:00; second hedgehog ANI-0018 as Bramble at Day 2 18:55:00; fox ANI-0000 as Ember at Day 2 19:00:00; badger ANI-0005 as Old Grey at Day 2 19:00:00; second fox ANI-0001 as Rusty at Day 2 19:20:00
- **PASS** Every minute, from every eye: every animal out drawn once (itself, a marker or in its district's count), where it is, and nothing drawn where no animal is: 841 minutes, 3364 views
- **PASS** Every minute, from every eye: drawn as the eye's distance says, journal animals never only counted: 841 minutes, 3364 views
- **PASS** Every minute, from every eye: journal animals tagged with name and kind, the same tag from every eye, no two alike: 841 minutes, 3364 views
- **PASS** Every minute, from every eye: a followed animal out of sight pinned where it was last seen, saying why: 841 minutes, 3364 views
- **PASS** Every minute, from every eye: where each followed animal is, in words, from the street: 841 minutes, 3364 views
- **PASS** Every minute, from every eye: drawing changes nothing: 841 minutes, 3364 views
- **PASS** Every minute, from every eye: a reopened save drawn the same: 841 minutes, 3364 views
- **PASS** Up close (street, under 150 m) each animal is itself; to 700 m a marker; beyond, counted by district with journal animals still marked: in the street: bodies 765 min, markers 0 min, counts 0 min, most drawn at once 17; aerial at 100 m: bodies 765 min, markers 0 min, counts 0 min, most drawn at once 17; aerial at 400 m: bodies 0 min, markers 765 min, counts 0 min, most drawn at once 17; aerial at 1.5 km: bodies 0 min, markers 761 min, counts 765 min, most drawn at once 13
- **PASS** Tags say name and kind; the two hedgehogs called Bramble are told apart by their numbers: Ember (fox); Rusty (fox); Old Grey (badger); Bramble (hedgehog ANI-0018); Bramble (hedgehog ANI-0020); Willow (roe deer)
- **PASS** Renamed mid-night: the tag changes from the next minute, the animal is the same: Ember (fox) -> Cinders (fox) (Ember (ANI-0000) renamed Cinders)
- **PASS** Followed animals out of sight are pinned where last seen, with why: 4360 pin-minutes over the night; e.g. Day 3 18:59:00 Bramble (hedgehog ANI-0020): in its nest since Day 3 06:16 (cannot be seen); last seen Day 3 06:16 at (-94 m, -39 m), 39 m from Road 4 (that is 130 m west from here)
- **PASS** Notices: each journal note told once while notes are asked for, none while not: 2 told; 0 while not asked for; 0 repeated; e.g. Day 8 12:00:00 Wildlife journal: Willow (roe deer ANI-0025): gave birth to 2 kids in its lying-up place (ANI-0033, ANI-0034)
- **PASS** What the view costs: under 2 ms for each eye's animals: 14 µs a view, 3364 views

## In words, from the street

- Day 3 18:59:00 Willow (roe deer): 325 m west; out in a field at (-276 m, -118 m), 38 m from Road 10
- Day 3 18:59:00 Bramble (hedgehog ANI-0020): in its nest since Day 3 06:16 (cannot be seen); last seen Day 3 06:16 at (-94 m, -39 m), 39 m from Road 4 (that is 130 m west from here)
- Day 3 18:59:00 Ember (fox): in its earth since Day 3 06:51 (cannot be seen); last seen Day 3 06:51 at (-359 m, 55 m) (that is 402 m west from here)
- Day 3 20:59:00 Willow (roe deer): 298 m south-west; out in a field at (-175 m, -238 m)
- Day 3 20:59:00 Bramble (hedgehog ANI-0020): 134 m west; out on open ground at (-99 m, -38 m), 38 m from Road 4
- Day 3 20:59:00 Ember (fox): 198 m north; out in cover at (101 m, 161 m)
- Day 3 22:59:00 Willow (roe deer): lying up in cover since Day 3 21:33 (cannot be seen); last seen Day 3 21:33 at (-256 m, -187 m) (that is 332 m south-west from here)
- Day 3 22:59:00 Bramble (hedgehog ANI-0020): 237 m west; out in a garden at (-193 m, 40 m), 34 m from Terrace pair path

## Notices shown (first ten)

- Day 8 12:00:00 Wildlife journal: Willow (roe deer ANI-0025): gave birth to 2 kids in its lying-up place (ANI-0033, ANI-0034)
- Day 12 12:00:00 Wildlife journal: Cinders (fox ANI-0000): died (natural causes)

## Saves for pictures

- `t34g4_markers.ecsave` at Day 3 19:56:00, look at (35.0, -26.0) m
- `t34g4_counts.ecsave` at Day 3 20:03:00, look at (35.0, -26.0) m
- `t34g4_street_named.ecsave` at Day 3 21:00:00, look at (-75.9, -31.2) m

## Pictures

Taken in the game (`--blank`, 1600x900, panels hidden with `EC_NO_PANELS=1` unless said) from the saves above. The animals are out at night, so the pictures are dark.

1. `1_close_up_bodies.png`: the camera 60 m out over Bramble (hedgehog ANI-0020) at Day 3 21:00: the animal as itself (a placeholder box) in its white journal ring, with its tag; another hedgehog's ring in its own colour. `EC_LOAD=out/t34g4_street_named.ecsave EC_CAM=-76,-31,60`.
2. `2_markers_250m.png`: 250 m out at Day 3 21:00: markers (post and rings) for every animal out, the two hedgehogs both called Bramble told apart by their numbers, Ember (fox) at the top. `EC_CAM=-100,-40,250`.
3. `3_counts_1500m.png`: 1.5 km out at Day 3 20:03: animals not in the journal counted by district ("1 hedgehog", "1 roe deer"), journal animals still marked and named, and grey pins where Ember (fox) and Bramble (hedgehog ANI-0020) were last seen (both in their homes). `EC_LOAD=out/t34g4_counts.ecsave EC_CAM=35,-26,1500`.
4. `4_street_whereabouts.png`: standing in the street 14 m south of Bramble at Day 3 21:00: the clock box says where the three followed animals are from here ("Bramble (hedgehog ANI-0020): 14 m north; out in a garden ..."), and Bramble's tag. `EC_CAM=-76,-45,16 EC_YAW=0 EC_VIEW=street`.
5. `5_largest_text_panels.png`: picture 2 with the largest text (`EC_TEXT=2`, as Ctrl+F4 twice) and the panels shown: tags that would be under a panel are left out.
6. `6_largest_text_street.png`: picture 4 with the largest text.
