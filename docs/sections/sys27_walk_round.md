# Section 23: giving up waiting to cross, and walking round to the junction (G1 decision 8)

Source: G1 decision 8 (Kevin, 11 December 2026: "follow all your recs"): "People on foot re-plan to
the nearest crossing after about 60 s of waiting at the kerb." It closes the first G1 note in
`docs/sections/sys27_contact.md` ("People never re-plan to the lights"), where one person waited 222 s
to cross Road 2 behind the queue at the T-30 lights, 15 m from the junction.

Status: merged as PR #25 (8e220ca). Evidence: `evidence/sys27_walk_round/t30_report.md` (T-30, 64 of 64), the save
`evidence/sys27_walk_round/t30_walk_round.ecsave` with its note, and
`evidence/sys27_walk_round_panel.png`. Tests: `crates/sim/tests/replan.rs` (4). Run it:
`cargo run --release -p ec_headless -- t30`.

## Design

1. **When.** Someone held at a kerb between junctions (where their door is on the far side of the
   street, or a footpath meets the road) for 60 s looks once for a better place to cross. Waits at a
   junction's own kerbs are unchanged: zebras, lights and the Highway Code's priority there already
   give them their turn.
2. **Where.** They follow the road they want to cross, both ways from where they stand, to the
   first junction each way (up to 250 m). For each, their walk becomes: along the pavement they are
   on to the junction, across there, and on to where they were going. They take the one that adds
   the least walking, as long as it adds no more than 200 m (about two and a half minutes) and
   crosses fewer roads between junctions than staying put. If there is none, they keep waiting as
   before.
3. **How the new walk is laid out.** The part already walked stays as it was. From the node where
   they stand, the rest is laid out again starting on the side of the road they are on, with
   crossing between junctions counted worse than crossing an extra road at a junction (they have
   just given up on that). A walk that turns back at a junction may now cross the road it turns back
   on there (only in a re-planned walk, so ordinary walks are laid out exactly as before). Their body
   moves on from where they stood without a jump.
4. **Together.** People walking together (a parent and children) give up and walk round together,
   on the same route.
5. **What you see.** The person panel says "walking round to cross at the junction with Road 1,
   Road 3 and Road 4 (JCT-0000); gave up crossing Road 2 at Day 1 04:05:03", and their note says how
   long they waited. Saved in the walker record (a new `Walker3` record, only for re-planned walks, so
   older saves and worlds with no re-plan save exactly as before).

## Results (T-30 busy crossroads, 24 people on foot)

| Control | Lost per walker (s, mean / worst) before | After | Crossings between junctions (count: total / worst wait, s) before | After | Walked round |
|---|---|---|---|---|---|
| Unmarked crossings | 5.4 / 26 | unchanged | 2: 32 / 26 | unchanged | 0 |
| Zebras | 1.9 / 38 | unchanged | 2: 44 / 38 | unchanged | 0 |
| Pedestrian lights | 7.4 / 38 | unchanged | 2: 44 / 38 | unchanged | 0 |
| Traffic lights with a green-man stage | 22.4 / 222 | 8.7 / 98 | 2: 410 / 222 | 1: 6 / 6 | 1 |

At the lights, Robin Walker 19 gave up after 60 s behind the queue, walked 15 m back to the
junction, crossed Road 2 on the green man and walked back on the far side. That changed the queue
enough that Robin Walker 23, who had waited 222 s, now crossed after 6 s. A new T-30 check per
control: nobody waited over a minute to cross between junctions. The run watches every wait at a
kerb between junctions second by second, however it ends (crossed there, given up to walk round,
or still going when the run stops), so the lights case reports the 60 s that Robin Walker 19 gave
up, not only the 6 s of the crossings made there. With the wait set to 90 s to try it, the check
fails as it should (review finding on PR #25).

## Regression

Across all 20 headless reports, only two things changed, both from the new rule:
- T-30 with traffic lights (above), and its final hashes.
- T-31 G2 part 4, "through a red light": the same crossroads under lights; one person walks round,
  so the final hash changed (a787ba56f68083aa to 267beff1f1f28d66). Every check still passes.
Everything else is identical (the GP report differs only in wall-clock time).

## Limits (honest list)

- **Junctions only.** They walk round to a junction, not to a zebra or pedestrian lights in the
  middle of a street: crossings away from junctions do not exist yet.
- **One look.** They look once, at 60 s. If nothing is within reach they wait as before, and they do
  not look again at that kerb.
- **No judgement of the wait.** They do not guess how long the queue will stand; a minute is the
  rule. Walking round can occasionally take longer than waiting would have.
- **The placeholder view draws people on the road's centre line,** so the walk round shows as the
  person going back to the junction and on; their body (used for the contact checks) is on the
  pavement and crosses at the junction.
