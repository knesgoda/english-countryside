# Section 17: red lights, zebras and people crossing as police evidence (SYS-27 COL-04, T-31 G2 part 4)

Source: PRD v0.18 SYS-27 COL-04 ("Police attend, secure the scene and determine modeled responsibility
from collision evidence, signals, give-way/stop controls, speed, conditions and actor behavior"), with
SYS-02/10 junction controls and T-30 G2 ("no ... ignored control"). Builds on Sections 9 and 14 to 16.

Status: branch `sys27/controls`, in review. Evidence: `evidence/sys27_controls/t31g2d_report.md` (8 of 8)
and its saves, `evidence/sys27_controls_red_light.png`, `evidence/sys27_controls_zebra.png`. Tests:
`crates/sim/tests/controls.rs` (5). Run it: `cargo run --release -p ec_headless -- t31g2d`.

## Design

1. **Everyone obeys the controls** unless a fixture hook says otherwise: `ignore_controls(car)`, like
   Section 15's "not looking". There is no random rule-breaking: COL-05 says not to spawn crashes for
   effect, and calibrated risk is a G5 item.
2. **What a driver ignoring them does at the stop line.** Goes on through a red light (red, or red and
   amber; amber is "stop if you can" and going on is not recorded), through pedestrian crossing lights
   showing red to traffic, past someone on or stepping onto a zebra, and past someone crossing an
   unmarked crossing of a road it uses (Highway Code rule H2 for turning traffic; nobody drives into
   someone already in the road). It still waits for vehicles inside the junction, gives way to priority
   traffic and stops at a Stop line: vehicles do not hit each other in this version.
3. **Every breach is recorded**: the vehicle, junction, approach, what it went through, when, and who
   it should have stopped for (and dogs with them): people on or stepping onto those crossings, and
   people waiting at the kerb where they have priority (a zebra, or an unmarked crossing a turning
   vehicle goes over). A zebra or crossing breach always names someone (tested over every driver). The log says "Alex Dunmore 76 went
   through a red light at JCT-0000 from Road 4 from the north (2 on foot there)".
4. **An impact follows from a breach** when it is within 20 s of it and the person or dog hit was one of
   those on the crossing then. The driver stops ignoring the controls after any collision.
5. **The police decide on that alone.** An impact that followed from a breach is the driver's fault,
   whatever the speed or the gap (had they stopped at the line, nothing would have happened):
   - red light or crossing lights: finding "red light", **dangerous** driving;
   - zebra: finding "zebra", careless driving;
   - someone crossing: finding "crossing", careless driving.
   With Section 15's rules: a death is an arrest ("causing death by dangerous driving" after a red
   light), a serious injury is reported ("causing serious injury by careless driving" at a zebra),
   anything less is reported for the offence itself ("failing to stop at a red light", "failing to give
   way at a zebra crossing", "careless driving"). Each impact is still judged on its own: a death that
   did not follow from the breach does not count against the driver.
6. **Checks.** The crossing check "nobody is on a crossing with a vehicle over it" now allows exactly the
   vehicles that went in on a recorded breach; take the record away and it reports them (tested). The
   controls record is checked too: people in order, breaches in time order, every link to an impact
   that really followed.
7. **Saves.** One optional chunk, `controls`, written only once a driver ignores the controls. New
   finding codes 6 to 8 (append-only). Nothing changes in a world where nobody did.

## What was built

- `crates/sim/src/controls.rs`: the hook, what would have stopped a vehicle at the line
  (`control_stop`), who was on the crossings (`people_on_legs`), recording a breach, linking an impact,
  the panel line ("Drivers ignored the controls: 1 red light; 1 collision followed") and the checks.
- `traffic.rs`: at the stop line a driver ignoring the controls skips the lights and the people on foot,
  and the breach is recorded as it goes in.
- `police.rs`: findings `RedLight`, `Zebra`, `Crossing`; `decide_with` (the pure decision with the
  breach for each impact; `decide` is unchanged); the reasons in words.
- `t30.rs`: the control set-up is a function (`apply_control`) so part 4 uses the same crossroads.
- `crates/sim/src/t31g2d.rs` and `ec_headless t31g2d`: the report.
- **Bug found and fixed (from Section 14):** someone crossing a street between junctions waited for a
  gap as if every vehicle near could move off at once, including vehicles held at a collision scene,
  so with a queue held behind a scene they waited until it cleared (over an hour; the 20-minute
  stranded check caught it in the red-light scenario). A vehicle held at a scene that stops short of
  their crossing is now no danger to them; one standing over it is waited for, and that wait says so
  and is not "stranded" while the scene is open. Also: someone down in the road after a collision on
  their last crossing was reported as "past the end of their crossing record"; they are held by the
  collision, not a kerb.

## Results (seed 0xEC0000300001, the T-30 busy crossroads with people on foot)

| Scenario | What happened |
|---|---|
| Through a red light | Lights with a green-man stage. Alex Dunmore 76 goes on at red at 04:04:42 with 2 people on the crossings and kills one. Found "went through a red light"; arrested for causing death by dangerous driving; car seized |
| Through the crossing lights | Pedestrian lights. Alex Ellery 5 (setting off 3 s late, the first driver whose drive ends this way) goes on while they show red with 3 people on foot there; one badly hurt. Reported for causing serious injury by dangerous driving |
| Over a zebra | Alex Lacey 12 does not stop for 2 people at the zebra; one badly hurt. Reported for causing serious injury by careless driving |
| Past someone crossing | Unmarked crossings. Sam Ingram 9 drives on while someone is crossing; badly hurt. Reported for causing serious injury by careless driving |
| The same driver obeying | Alex Dunmore 76 waits at the red light; no collision; gets where they were going |
| Nobody crossing | Sam Ashby 1 goes through a red light with nobody on the crossings: recorded, no collision, no case |
| Splits | The red-light run the same a second at a time, in jumps, and through saves as the driver goes through and while the police are at the scene |

Every other report (acceptance, T-04, T-05, T-07, T-11, T-22, T-28, T-30, T-31, T-31 G2 parts 1 to 3,
GP, life) and every save is unchanged.

## Limits (next sections)

- Drivers only break controls when a fixture hook says so; no calibrated rate (G5, COL-05).
- People on foot always obey the green man and wait for gaps: nobody crosses against the lights yet.
- Vehicles do not collide with each other, so a red-light runner still waits for traffic inside the
  junction; a Stop line is always obeyed.
- Breaking a control with nobody hurt is recorded but not enforced (no cameras or fixed penalties).
