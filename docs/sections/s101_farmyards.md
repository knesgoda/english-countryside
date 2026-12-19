# Section 101: demolishing farmyards (register L1: GP-094, part 8)

Status: merged. Every kind of building the player can place in the village can now come down
except landmarks (opened castles). The register row stays partial for those. Tests:
`crates/sim/tests/farm_closing.rs` (8) and `closing.rs` (the refused example is now a landmark).
Sim and headless suite 1,042 pass, game 252.

## When a farmyard is refused

- its hands are out in its fields, or on the way there;
- a harvest is under way (part of a ripe field cut): let it finish;
- grain waits in the granary for the merchant's lorry (the gateway contract): let it be collected;
- its shepherd is out with the flock;
- it is lambing time (a ewe due within two weeks, or a lamb under a week old);
- the flock would have to go to market over a shut county road.

## What happens when it comes down

- The flock is sold up: lambs by weight, ewes and rams at the cull price (a game choice: the
  market's floor). The hay left in store goes with the yard. The flock's record stays, marked sold
  up, so its history is kept.
- Any grain still in the store is sold to the merchant.
- A crop in the ground is lost; it is recorded as a harvest of nothing. Seed bought for a sowing
  not yet started is lost too.
- Its fields go with it. Their records stay, so field numbers never move, but they hold no land:
  roads, buildings, rail, brooks and new fields (even of the same name) may go there, wild animals
  no longer find farmland there, the land can be shaped again, and the game no longer draws their
  hedges or crop. Their pastures go.
- The farm's business closes as any other does (wages to date, staff out of work, what is left to
  the owner). An overdraft is repaid by the owner from their savings, keeping back £1,500 to live on
  (`OWNER_KEEPS_P`, a game choice); the bank writes off the rest.

## Review

Code review (medium): 4 found, all fixed. A click on the old field's land opened the gone field
(the game now skips gone fields, and an inspected gone field closes); wildlife still saw farmland;
shaping the land was refused by a gone field; the owner's whole savings went on the overdraft (now
a reserve is kept, test seen failing first). The wildlife fix also has a test seen failing first.
