# Section 47: wild animals you can name and find again (T-34 G2; SYS-12, 17, 18, 21, 22, 24; GP-096)

Source: T-34 (G2): "Name a fox, hedgehog, badger and two more animals, follow them through
habitats, chunks and LOD tiers, save while they are offscreen, load and find them again. Rename,
untrack, forget, duplicate-name, notification-off and death or migration cases are covered."
Until now the map had sheep and dogs but no wild animals at all. This section adds foxes, badgers,
hedgehogs and roe deer as individuals living their own lives on the map, and a journal where the
player names and follows them.

Status: merged as PR #50 (d5b3a5d) after 2 Codex findings fixed (below). Evidence: `evidence/t34_wildlife/wildlife_report.md` (23 of 23), and the
game at night with a named fox (`named_fox.png`) and the journal (`journal.png`). Tests:
`crates/sim/tests/wildlife.rs` (16); each was checked to fail when the rule it covers is taken
out (19 deliberate faults, all caught). A game test checks picking, the name box, the journal keys
and the panels (`builder.rs`, `wildlife_tests`). The animals' rules are part of the world's
integrity checks. Run it: `cargo run --release -p ec_headless -- wildlife`.

Regression: all 42 earlier reports and the scale curves give the same results; only timings
differ (wildlife is off in every earlier fixture). Suite: 543 tests, and 11 in the game.

## Design

**Who lives here.** Each animal is an individual with its own number (never used twice), sex,
age, mother (when born here), home and fate. Nobody owns, feeds or keeps them. The ground (the
village and the 300 m of country the game draws round it) is looked at in 20 m squares: built on,
street, field, garden (within 30 m of a house), cover (80 m or more from any building and 40 m
from any street: the hedges, banks and copses round the village) or open ground (greens, verges,
rough grass). How many of each kind the ground has room for comes from its area:

- Foxes: a pair to an earth, one earth to every 100 ha (at least one), 40 m or more from buildings.
- Badgers: a clan of 4 to 8 adults to a sett, one sett to every 70 ha of quiet ground (100 m or
  more from buildings).
- Hedgehogs: one to every 1.4 ha of garden and one to every 8 ha of other ground, each with its own
  nest.
- Roe deer: one to every 20 ha of ground 120 m or more from buildings, each lying up in cover.

**Nights out.** At noon each animal's next 24 hours are worked out and kept: where it goes, when,
and when it is back. It walks out from its home and back in straight legs that never pass through
a building, stopping to forage, at its own pace, preferring the ground its kind likes (hedgehogs
gardens, badgers fields, deer fields and cover, foxes anywhere). Foxes are out from about sunset
to sunrise and cover 6 to 10 km; badgers 2 to 5 km; hedgehogs 1 to 2 km; roe deer feed at dawn
and dusk. Where a range runs past the edge of the map the animal goes beyond it for a while, and
cannot be seen until it comes back.

**The year** (the villager year's 28 days stand for 365 from 1 March):

- Fox cubs are born in the earth in mid-March (day 1), 3 to 6 to a litter, first come out in late
  April, then range with the family. From October to January (days 17 to 24) the young dog foxes
  and half the vixens leave.
- Badger cubs are born in early February (day 26), 1 to 3, and come out about ten weeks later. A
  third of the young boars leave in autumn, and the youngest leave a sett with more than 8 adults.
- Hedgehogs hibernate from mid-November to late March (days 19 to 21, waking on days 1 to 3).
  Hoglets are born from late May to July, 3 to 6, and go their own way at about eight weeks.
- Roe deer kids are born from mid-May to mid-June, usually twins, lie hidden for their first days,
  then follow their mother until the next spring, when the young bucks go and the young does
  settle near her.

Deaths are natural and come at noon, at home, at each kind's rates. Young that cannot fend for
themselves die if their mother dies (a fox's cubs live on if their father does, a badger's if
anyone in the sett does). Young with no room on the map walk off it by the nearest edge. When there
is room, a newcomer may walk in from beyond the map at night.

**Building.** A building put up where an animal's way or home was is never walked through: anyone
whose night crosses it goes home another way, and a home built over is moved (the report puts a
cottage over a hedgehog's nest while it is out: it walks to its new nest 178 m away).

**The journal** is its own save chunk, read by nothing the animals do. Five journaled commands:

- `SetWildlife { on }` (tag `wildlife`): turns the animals on, settling those the ground has room
  for. On in a new game; off in older saves until turned on. Refused off once animals live here.
- `NameAnimal { animal, name }` (tag `nameanimal`): names or renames one, keeping its number. Names
  are 1 to 40 letters with no control characters; two animals may share a name (the reply says
  so). An animal joins the journal only while it can be seen, so cubs still in the earth cannot be
  named. A rename keeps the old names in the record.
- `TrackAnimal { animal, on }` (tag `trackanimal`): follow it, or stop following it (it stays in
  the journal).
- `ForgetAnimal { animal }` (tag `forgetanimal`): takes it out of the journal; the animal lives on,
  and if named again later it starts afresh.
- `SetWildNotes { on }` (tag `wildnotes`): notes on births, deaths, leavings, hibernation and
  animals seen again after three days or more. Off unless asked for.

Each journal entry keeps its first and last sighting: the last moment it was out in the open on
the map, wherever the camera was. An animal that cannot be seen says why (in its earth, too young
to come out, hibernating, beyond the map's edge, dead, gone) and when and where it was last seen,
never a made-up position. Those that die or leave stay in the journal, marked archived, with how
and when.

**Levels of detail.** The same kept round gives the exact position (drawn and picked in the game),
the status and record (panels, journal) and the counts by 250 m district (the village panel and
any distant view). The report checks all three agree every minute through a followed night.

**In the game.** Animals out in the open are drawn as placeholder boxes in their kind's colour with
a ring round each (white for journal animals, yellow for the one inspected). Click one to inspect
it; Enter opens a name box (the village waits while it is open; Enter keeps the name, Esc lets it
go); T follows it in the journal or stops following; Shift+T forgets it; F follows it with the
camera while it can be seen. F4 opens the journal (Shift+F4 notes on or off). The village panel
counts each kind and those out now.

## Sources

| figure | value | source |
|---|---|---|
| Fox territories | 10 to 70 ha (average 40) at Boar Hill; 100 to 250 ha on Oxford farmland | Macdonald 1987, via Wildlife Online |
| Fox night | about 8 km a night | Bristol studies, via Wildlife Online |
| Fox litters | 4 to 5 cubs, born March to May, out late April or May, leave October to January | Mammal Society; PTES |
| Fox deaths | 75% in the first year, then 50% a year | Macdonald and Reynolds 2004, via Wildlife Online |
| Badger groups | 4 to 8 adults; mean 6.74 (England and Wales) | Mammal Society; Judge et al. 2017 |
| Badger territories | about 70 ha in south-west England, about 40 ha in Gloucestershire | Wildlife Online |
| Badger cubs | born February, 1 to 3, out at about 8 to 12 weeks | Mammal Society; PTES |
| Hedgehog density | one per 4 ha in rural Oxford, almost one per hectare on a London golf course | Wildlife Online |
| Hedgehog decline | at least 30% in towns and 50% in the countryside since 2000 | BHPS/PTES, State of Britain's Hedgehogs 2022 |
| Hedgehog nights | 1 to 2 km a night; hibernate November to end of March; young May to August, up to 7 | PTES |
| Roe deer kids | usually twins, born May to June; most live until 7 | Mammal Society |
| Roe deer activity | peaks at dawn and dusk | Wildlife Online |
| Population | fox 357,000, hedgehog 879,000, badger 562,000 in Britain | Mammal Society population review |

Design calls: cover is ground far from buildings and streets (the map has no woods of its own);
badger, hedgehog and deer death rates (no British rates found); badger range per night; roe deer
at one to 20 ha; hedgehogs at one to 1.4 ha of garden and 8 ha of other ground (the published
densities less the declines); the oldest ages (fox 9, hedgehog 7, badger 14, roe deer 16); a
newcomer's chance of 1 in 4 a day where there is room.

## Results

`ec_headless wildlife` (under a second) takes T-19's managed hamlet (Brookside, 50 homes, its
farm's two fields), turns wildlife on at noon on its first day, and runs a story world and its
twin side by side for 44 days. The twin gets every command but the journal ones.

- The ground has room for 1 fox earth, 1 badger sett, 12 hedgehogs and 3 roe deer; 5 foxes, 8
  badgers, 12 hedgehogs and 3 roe deer settle, each home on ground its kind can use.
- Two foxes, a hedgehog, a badger and a roe deer are named as each is first seen out on the first
  night. A fox and the hedgehog are both called Bramble; the fox is renamed Ember, keeping its
  number, and the hedgehog stays Bramble. Seven requests that cannot be done are refused with the
  reason.
- Followed every minute for a night: seen in fields, gardens, cover, on a street and on open
  ground, across 121 crossings between 250 m districts; never inside a building, never faster than
  its kind; the three levels of detail agree every minute; out of sight, each says where it was
  last seen and never a made-up place; the journal's last sighting is the last moment it was out.
- Saved at 21:35 with the roe deer lying up out of sight, loaded, and run to 23:00 the next night:
  the same world, the same animals in the same places.
- Stopped following and followed again, forgotten and named again later (as Prickles, with no old
  name carried over).
- A cottage over a hedgehog's nest while it is out: it walks to a new nest, and no round crosses
  the cottage.
- Young are born with new numbers, cannot be named before they come out, and can after (a roe kid,
  Pip, named on its first evening out). A followed hedgehog hibernates and says so.
- Followed animals die or leave: archived with their true fate and last sighting (Ember died on
  day 12; Pip left by the south edge on day 34 with its siblings).
- Every animal is accounted for: settled, born or arrived, less died and left, equals those on the
  map, for each kind. Over the run 28 settled, 61 were born, 8 came in, 21 died and 46 left.
- The twin, with no journal, agrees on everything else after every step, and its wildlife chunk is
  the same byte for byte at the end.
- The journal costs about 240 bytes an animal; the animals add about 4 ms a day to the hamlet.
  Older saves load with no animals, and worlds without them save no wildlife chunks.

## Fixed on the way

- Fox cubs never came out to play by the earth: their steps (80 m at least) were longer than the
  40 m they keep to while young, so no outing could be planned and they stayed in until six days
  old. Steps are now never longer than the range allows; cubs come out on their third evening and
  keep within 40 m (found by checking the test against a deliberate fault).
- A journal animal's last sighting missed the moment it went in or went beyond the edge; the
  ends of each leg now count as seen.
- Hibernation was judged by the calendar day rather than the night's, so a hedgehog could be
  hibernating at 01:00 and not at 23:00 the night before.
- Dens sat near the map's edge, so ranges ran off it; homes are now chosen away from the edge on
  ground the kind likes (hedgehogs mostly in gardens).
- Yearling roe deer "left" but stayed with their mother; a kid copies its mother's night only
  when it is not leaving.

## Review

Codex found two things, each reproduced by a failing test first:

1. Step lengths were squared after widening the signed offsets, so a negative offset overflowed:
   in a debug build every wildlife test panicked (release builds wrap to the right answer). The
   offsets' sizes are now squared instead; the wildlife tests and the report pass in a debug
   build.
2. The notes switch only changed the journal's heading: notes were written whether asked for or
   not. They are now written only while notes are on (`notes_come_only_while_asked_for` names five
   animals with notes off for 40 days, then on for 10, then off for 10).

## Limits

- No woods or hedges as features: cover is worked out from distance to buildings and streets.
- No road deaths or other harm from traffic (SYS-27's wildlife collisions come later), no garden
  fences or hedgehog highways (GP-010A), no feeding or disturbance by people.
- Deaths come at noon at home; no predators, disease or bad winters.
- Hedgehogs often leave the hamlet because its ground has room for 12.
- Animals are placeholder boxes; the journal is a text panel. Accessibility of the journal,
  notifications and drawing at a distance come with G3 to G6.
- Only these four kinds; birds, bats and others later.
