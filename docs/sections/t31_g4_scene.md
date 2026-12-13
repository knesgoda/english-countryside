# Section 63: collisions shown without injury (T-31 at G4)

Source: T-31 (G4): "non-graphic fall/recovery visuals and responders match incident state". SYS-27
COL-01 ("trigger a physically plausible fall or recovery ... Use non-graphic presentation by
default"), COL-02 (outcome classes with no clinical detail or gore), COL-03 (the response sequence,
"fatal cases follow appropriate non-graphic handling"), COL-05 (rendering consumes authoritative
state and may not create extra deaths or cases) and COL-06 ("Show gentle/non-graphic notification
and allow skipping close-up impact visuals").

Status: built on branch `g4/incidents`. Checks: `ec_headless t31g4` (19 of 19, about 27,000
seconds of seven scenes checked every second). Evidence: `evidence/t31_g4/` (`report.md`, seven
pictures and `contact_sheet.png`). Tests: `crates/placeholder_view/tests/t31g4.rs` (6) and the
game's `scene_view` tests (8).

The simulation is unchanged. Everything here reads the case record the G2 sections already keep
(each casualty's state and outcome, each need's service, state and arrival, each responder's
stage) and draws it. Nothing drawn is written back, and a test compares the world's hash before
and after drawing every minute.

## Design

- **`ec_placeholder_view::scene`** turns each open case into a `SceneVisual`: who is at the scene
  and how each is shown (`Pose`), the crews out of their vehicles, the tape, and which ambulances
  have their doors open. Pure and deterministic: the same world always gives the same scene.
  - Poses: hit with a minor injury, sitting up; hit and badly hurt, lying, then on the
    stretcher once the paramedics have worked half their 25 minutes; someone not hit (staying
    with the one who was), kneeling; died, lying still until a crew has seen them (the
    ambulance's work done, or ten minutes into it), then covered. A dog lies (never a
    stretcher); a dog that died is covered once the police have arrived. Anyone aboard, in
    hospital, at the vet or home is not at the scene.
  - Crews: ambulance and police crews of two, the animal rescue driver and recovery truck
    driver alone. Paramedics kneel either side of the person their ambulance came for (not
    once covered); the animal rescue driver beside the dog. Police: one at the scene, one at
    the tape. Others stand at the back of their vehicle. Crews are out only while their need is
    being worked and the vehicle has pulled up.
  - Tape: blue and white across the road at the cordon either side, while the police are there.
  - People hit together stop at almost the same spot, and the car can stop over where someone
    fell. Each is drawn where they stopped if that is clear of the car and of the others,
    otherwise moved along the road to the first clear spot (at most about 7.6 m away). In the
    game they fall from where they stopped to that spot.
- **`ec_game` `scene_view`**: draws it. A short fall (0.7 s, slow then quick) the first time a
  fresh collision is seen, getting up (1 s) when someone sitting or kneeling is helped up and
  walks on, a stumble when a contact was harmless. People at a scene are drawn life-size beside
  their crews. Stretchers with legs, wire crews with a hi-vis band, the cover (grey), the tape
  on posts. Blue lights flash on the way under blue lights and while pulled up at the scene, not
  on the way back. An ambulance whose crew are with someone has its back doors open. Incident
  rings (a map mark) are drawn only from above.
- **Gentle presentation** (Ctrl+F6, or `EC_PRESENT=gentle`): no falls, stumbles or getting up,
  and anyone lying is under a blanket. Both presentations show the same scene from the same case
  record, so the crews, tape and lights still match the case.
- **A notice** when a collision happens: "A collision on Mill Lane: the emergency services have
  been called (the village panel has the case)". It names no outcome.
- **`ec_placeholder_view::t31g4`** (`ec_headless t31g4`): seven scenes from the G2 fixture
  (a minor injury, a serious one, a death, three hurt at once with two ambulances in the county,
  a dog hurt, a dog killed, and the same contact with harm off), each watched every second until
  ten minutes after the scene is cleared. At every second: everyone at the scene drawn once, near
  where they stopped, clear of the car and of each other; each drawn as their state says; nobody
  hurt also drawn walking; crews out only while at work and beside who they see to; tape only
  while the police are there; doors and lights by stage; nothing left once cleared. Every minute
  the world is drawn and its hash compared; at every change of the scene a save is reopened and
  drawn the same. Saves of each look go to `out/t31g4_*.ecsave` for pictures.

## Fixed from looking at the pictures

Each was shown with a failing test first:

1. The three hurt at once were drawn on top of each other (one shape for three people). Now
   spread along the road; a check at every second keeps people at one scene 1.8 m apart.
2. A dog (and, at the moment of impact, a person) was drawn under the car that had stopped over
   it. Now drawn clear of the car; checked every second.
3. The "crew" picture was saved when the police first pulled up, before the paramedics. It is
   now saved once a crew is beside the one hit.
4. The street tool's cursor (a yellow wire ball) stood in the screenshots. `EC_NO_PANELS=1`
   now hides it with the panels.

## Design calls

- People at a scene are drawn life-size (1.7 m) so the crews and the stretcher fit beside them.
  Walkers elsewhere are still the 3 m placeholder capsules, so someone hit grows smaller as they
  fall and larger as they get up. Production art will make these the same size.
- A death is shown as someone lying still until a crew has seen them, then covered: the cover
  says what happened without anything else being shown. The notice never says.
- The presentation is a view setting: it is not saved with the world and goes back to standard
  when the game restarts. It belongs in the settings menu at G5 with the harm setting.
- Blue lights stay on while pulled up at a road scene, as crews do to warn traffic.
- The scene is drawn the same whether it was watched from the start, come upon later or opened
  from a save, except that a fall is shown only for a collision first seen within a minute of
  it happening (nothing is replayed).

## Limits

- Placeholder shapes and motion: no authored or approved fall, recovery or vehicle animation
  (the G4 gate's "approved" animation waits for production art), no faces, no stretcher being
  wheeled to the ambulance (the patient is drawn on it, then aboard).
- A recovery truck's driver is drawn at the back of the truck, but none of the seven scenes
  calls one, so that has no check here. Fire crews are not sent to collision scenes in the G2
  response.
- One presentation for the whole game; no close-up camera on a scene.
- No sound.

## Try it

```
cargo run --release -p ec_headless -- t31g4
EC_LOAD=out/t31g4_serious_crew.ecsave EC_PAUSED=1 EC_CAM=-240,2.6,16 EC_YAW=20 EC_DAYLIGHT=1 \
  cargo run --release -p ec_game -- --blank
```

`EC_DAYLIGHT=1` holds the sky at midday (the scenes happen before dawn) and `EC_NO_PANELS=1`
hides the panels and the tool cursor; both are for screenshots. The scenes are at (-240, 2.6),
(-100, 2.8) and (-160, 2.0).
