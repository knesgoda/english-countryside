# Section 37: the G2 ten-year soak (G2 exit evidence; T-28 G2)

Source: the G2 exit evidence asks for a "ten-year soak, scale and fidelity evidence, behavioral
T-28, and successful blank start, shared service and small-hamlet recovery fixtures (T-08/T-19)".
T-28 at G2 "verifies reconciled transfers and ledger, consistent time and access, and recovery
after interruption". The blank start and hamlet recovery are Section 36 (T-19); the shared
services are Sections 32 to 34 (T-08). This section is the soak, and T-28's G2 half.

Status: merged as PR #40 (4572c06) after 1 Codex finding fixed (each road's gritting overlay shows
its own council's salt). Evidence: `evidence/soak/soak_report.md` and `evidence/soak/two_villages.png`.
Tests: `crates/sim/src/soak_tests.rs` (15, one for each fix, each checked to fail with its fix
taken out). Run it: `cargo run --release -p ec_headless -- soak` (about two and a quarter minutes);
it also writes `soak_halfway.ecsave` (the first seed at the start of year 7) for the game.

## What runs

Two villages with every G2 system on, left alone for ten villager years (28 game days each, years
2 to 11), from three seeds (`0xEC37_0001` to `0xEC37_0003`):

- **Brookside**, grown from the seed (`brookside::village_seeded`), with Mill Brook and flood harm,
  a farm with Top Field in winter wheat and, from the first spring, Brook Piece put down to grass
  with 30 ewes and a ram; the county bus stop, its school, a fire station, the surgery, the church,
  two shops, the pub and the original carrier's yard.
- **Thornley**, founded with its own parish council two kilometres west down a new lane: a street
  of 34 homes, a shop with a flat over it, a bus stop and a second carrier's yard back in Brookside.
  Brookside's school keeps 32 places for Thornley's children (paid by the place, Section 32) and its
  fire station covers Thornley for 40% of the crew's pay (Section 33). Both villages have first
  responders (Section 34).
- **A branch line** from the main line with a station in each village (Section 35).
- Management, with each council's start-up grant; weather; winter roads with every street on its
  own council's gritting route; the regional economy; building condition with the councils
  repairing; funerals; 999 calls; fires; collision harm; newcomers up to the 74 homes; the map in
  districts 250 m across (T-28).

## What is checked

- **Every hour**, everyone: nobody on the move for more than 5 hours in the same way (12 hours with
  a handcart), nobody away from home for more than 36 hours outside hospital, and everyone counted
  in the district they are actually in.
- **Every week**: every invariant (people, stock, money, places).
- **Every day**: hunger, by village.
- **Every year**: the save loads back to the same world; each council's books; births, deaths,
  households, work, wheat, and the money that went between the two villages.
- **Interruption**: the first seed's save at the start of year 7 is loaded into a fresh world and
  run on to the end; it must end with the same state hash as the run that was never stopped.
- **The districts change nothing**: a twin of the first seed built without districts must end in
  the same world (hash without the districts' own bookkeeping, as in T-28).
- **A crash while saving**: the halfway world saved the safe way; a crash half way through writing
  the next save; the last good save still loads; the half-written temp file does not; the next save
  goes through and keeps the old one as `.bak`.
- **Calibrated ranges**, over all three seeds: deaths against the life table, births against
  England and Wales's fertility since 2016, unemployment 1-10% (ONS 4.6%), each village under 2
  hungry person-days per 1,000 (Food Foundation), each council's ordinary income covering its
  ordinary bills every year, wheat in Defra's range. The sources and design calls are Section 36's.

## Results

19 of 19 checks pass (`evidence/soak/soak_report.md`, 2 minutes 13 seconds on the cloud machine,
release build):

- Three seeds ran ten villager years each, 33 to 40 seconds a seed with the hourly checks; the
  slowest villager year took 4.0 seconds for about 218 people.
- 4,066,872 hourly looks at everyone found nobody stuck on the move, nobody away from home for more
  than 36 hours outside hospital, and nobody counted in the wrong district.
- 120 weekly invariant checks were clean. Every yearly save loaded back to the same world (about
  12 MB by year 11). Year 7's save, loaded and run on, ended with the same state hash as the run
  that never stopped; so did the twin without districts. A crash half way through a save left the
  last good save loading, and the next save went through and kept a `.bak`.
- Brookside grew from 94-104 people to 110-118 and Thornley from 83-93 to 87-100, with 73 or 74 of
  the 74 homes lived in throughout.
- 37 deaths against 41.7 expected from the residents' ages; 64 births against 70.7 expected at 1.41
  children per woman and 90.8 at 1.81 (within the Poisson range of the lower).
- Unemployment averaged 3.5% to 4.6% (ONS 4.6%). Hunger was 0.06 to 1.16 person-days per 1,000 in
  each village (the line is 2).
- Each council's ordinary income covered its ordinary bills every year; Thornley's thinnest year
  was £534.75 in hand.
- Wheat averaged 8.15 t/ha over 30 field-years (7.22 to 8.50).
- The villages paid each other in every run: 10,134 to 10,728 payments, £212,000 to £322,000, in
  wages, shopping, carriage and the shared school's places.

The 33 older reports, run again against main, keep their pass counts. Their numbers and hashes
move where the fixes reach them: children now come shopping, shoppers walk on or come back, the
dense district sells more, and a parent fetching from school goes by the shop.

## Found and fixed

The soak's first runs failed most of these checks. Each fix below has a test that fails with the
fix taken out.

| Found | Fixed |
|---|---|
| A shopkeeper in hospital still counted as serving, so shoppers went to a shut shop. | Staff in hospital or an ambulance's care do not staff their shop (`staffed_at`). |
| Shoppers turned away from an empty, shut or unstaffed shop went home with nothing. | They walk on to the next shop farther from home, if it is within 30 minutes' walk, open and staffed when they would get there, and what they planned next (after the walk home, too) still fits. After three turn-aways in a day they go home: in the dense district a mother walked on past 30 corner shops and missed fetching her children. |
| A shop that sold out every Monday reordered only what it had sold. | What shoppers wanted from an empty shelf counts towards the next order. |
| A parent alone at home with children of 3 to 10 and no school that day never left to shop. | With nobody else free to mind them, the children come along. |
| A boy of four was left at Thornley's shop for days after his father was taken ill there. | The household plans again at once; a child stranded anywhere but a home or school is fetched first, by a grown-up who is there, else one free today, else whoever finishes work first, who leaves work and stays home with them. |
| A mother at the shop with two children took one home at a time and could not leave the other: she was there for years. | Brothers and sisters in the same place are fetched together. |
| A GP who fetched the children from a relative's at half past six was given the shopping every day, after the shops had shut. | The shopping goes to whoever is free today, else to whoever finishes work first. |
| Thornley's council could not grit its own roads: gritting was the parish's alone. | Each council grits its own roads at its own cost; the save keeps when each council's route was last salted. |
| A carter ran rounds until nine at night while crates kept coming. | A carter back after their shift ends goes home; crates wait for the next shift. |
| When one carrier's carter was in hospital, two shops' crates sat at the county road for a week while the other yard's carter had half of each day free. | A crate whose yard has no carter fit to work goes to the least busy other yard that can reach it; the first carrier passes the carriage on. |
| Shoppers turned away from a full shop stood inside until they were due home, keeping it full for everyone after them. | They leave at once, try another shop within 30 minutes if there is one, or come back in half an hour (up to three tries a day). |
| A shop worker who could not pay the train fare home was left in the towns for three days. | From the towns the bus takes everyone home, as it already did at its stop there: the fare is a return, checked on the way out. |
| Run again after these fixes, T-19's hamlet lost its only carter to hospital for eleven days, and both shops ran out for six: with one yard there was no other carter to hand the crates to. | A relief carter's post opens at the yard while its carter is away, on the same hours. Someone looking for work takes it at their next day's planning; the owner tops up the wages from savings where the carriage does not cover them; the post is given up when the carter is back. |
| Run again, the condition report found the flat above a shop without new wiring for a year: the shop was £61 short of the job while its owner had savings. | The owner puts in what the business is short of a repair, as they already did for a restock, if their household can spare all of it; otherwise the job waits as before. |

One set-up choice changed too: the shared school first kept 12 places, and Thornley had 22 to 28
children aged 3 to 16 for all ten years. The rest stayed home, a parent stayed with them, and
unemployment ran near 10%. An English council must find every child a place, so the soak keeps 32;
unemployment fell to 3-5%.

The game's ground now stretches under everything built, with 300 m to spare: Thornley, two
kilometres west, had stood over the void beyond the first map.

## Limits

- A shared school with fewer places than the partner village has children leaves the rest at home
  all day: nothing yet makes a council find them places elsewhere.
- Saves grow by about a megabyte a villager year, most of it the ledger: a city run for decades will
  need the old ledger folded into yearly totals.
- Children aged 3 to 10 with no school that day only come along shopping; nobody else minds them,
  so a working parent at home with them stays in.
- One lane joins the villages and nothing here closes it for long; the hamlet's road closure and
  recovery are Section 36's.
- The twin without districts is compared without the districts' own bookkeeping (T-28).
- A relief carter is found only among people already looking for work in reach of the yard; with
  nobody looking, or an owner with no savings to pay one, the crates still wait.
