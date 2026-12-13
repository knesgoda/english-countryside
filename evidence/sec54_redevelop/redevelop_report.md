# Section 54: redeveloping lived-in houses (T-23)

Build ec_headless 0.1.0 (5db0baa, release, linux x86_64), seed 0xec540001, 23.61ms. 20/20 checks pass.

- [x] a plot is not divided through its house: Err("1 Market Street: the line would run through 1 Market Street")
- [x] plots join and divide; the house keeps its id, name and history: front 12.3 m, joined 25.6 m; new plot 1A Market Street; 1 Market Street history: built by private builders | its plot was joined with 3 Market Street | its plot was divided: 1A Market Street was taken off its side
- [x] the new plot is lettered and its house goes by its address: 1A Market Street; parcel history: Spring day 1, 2026, 12:00: made from part of 1 Market Street
- [x] a home someone else owns is refused in Management, with the reason: Err("26 Market Street is not a council home (a landlord in the towns lets it): in Management only its owner could build there")
- [x] undo takes back a project just begun, exactly: Ok("Works begun at 2 Market Street: a two-storey rear extension (£72,000, 8 days of work)"); Ok("Undone: Works begun at 2 Market Street: a two-storey rear extension (£72,000, 8 days of work)")
- [x] the preview shows what stays open, what closes, the access and the cost: 12 lines, £60,500
- [x] a second project waits for the one crew, and says so: waiting for the builders: they are at 2 Market Street
- [x] the extension is built while the household lives there, and sleeps one more: Done, sleeps 6 (was 5), footprint Some(65)
- [x] during the fit-out the household lives upstairs by their own door: The Brook household: Works 1: a shop below, rooms above (under way) /  Phase 2 of 2: shop fit-out, day 1 of 4 /  Ground floor closed; the household upstairs by their own door /  Reserved £60,500, spent £38,675 (materials £24,200, labour £14,475), materials used £9,650
- [x] a paused project keeps its closures and spends nothing while delayed: spent £0 over 3 days paused
- [x] a delegate without the building-works power gets a clear reason; project and books unchanged: Err("the parish's delegate cannot do that: building works is not one of its powers (it has school places, council homes and the prevention service)")
- [x] saved halfway, it reopens with its phase, reservation and closures: hash b983beff8c271c2d
- [x] resumed: the shop opens with its staff, stock through the ledger and books; the home is upstairs: Done; shop Some("4 Market Street shop"); staff 2; 
- [x] cancelled: the ground floor is back in use, their own door stays, money and materials reconcile: reserved £60,500, spent £38,675, released £21,825, written off £14,550
- [x] closing the only way upstairs needs a rehousing plan: Err("8 Market Street: the works would close the only way upstairs while the Dunn household live there: build their own door first, or rehouse them")
- [x] rehoused: the household moves to the held home, then back to the rooms above: The Dunn household now at 8 Market Street
- [x] with the power the delegate begins works, counted against its year: Ok("Works begun at 6 Market Street: a two-storey rear extension (£72,000, 8 days of work)"); spent this year £72,000
- [x] money, labour, homes and utilities reconcile; nobody is left without supply: spent £265,000 = ledger £265,000; crew days 28 = work days 28; homes shut 0; 
- [x] the builders' day is scheduled once while work runs, and stops after: 0 queued, running false
- [x] the journal replays to the same street: 4a52fe9041972df4 vs 4a52fe9041972df4

## What happened

    19 homes on Market Street; 8 lived in; council £3,192,982.32
    Divide 1 Market Street's plot at 6 m: Err("1 Market Street: the line would run through 1 Market Street")
    Join: Ok("Joined 3 Market Street into 1 Market Street: one plot with 25.6 m of front")
    Divide again: Ok("Divided 1 Market Street: 1A Market Street is a new plot with 13.3 m of front")
    Build on the new plot: Ok("built 1A Market Street (Detached house); levy £15,934.32 paid to the parish by the builder (parish now £3,208,916.64)")
    Extend a let house: Err("26 Market Street is not a council home (a landlord in the towns lets it): in Management only its owner could build there")
    Extend 2 Market Street: Ok("Works begun at 2 Market Street: a two-storey rear extension (£72,000, 8 days of work)")
    Preview, shop below with their own door first:
      4 Market Street: a shop below, rooms above (the Brook household (4))
      Phase 1: own door and stair (2 days of work from about day 2, £12,000)
        stays in service: the home and its front door, water and power
        closes: nothing
        access or move: a second front door and a stair are built
      Phase 2: shop fit-out (4 days of work from about day 5, £48,500)
        stays in service: the rooms upstairs, water and power upstairs
        closes: the ground floor and the old front door
        access or move: upstairs by the household's own door and stair
      Then: a shop on the ground floor, its staff and opening stock; the Brook household (4) upstairs
      Authorized by you for the parish
      £60,500 reserved now: the parish pays
    Convert 4 Market Street: Ok("Works begun at 4 Market Street: a shop below, rooms above (£60,500, 6 days of work)")
    Day 3: Works 0 at 2 Market Street: rear extension, day 1 / Works 1 at 4 Market Street: own door and stair, waiting for the builders: they are at 2 Market Street
    Day 12: Works 0: a two-storey rear extension (finished) /  Reserved £72,000, spent £72,000 (materials £28,800, labour £43,200), materials used £28,800, released £0, written off £0
    Day 14: Works 1: a shop below, rooms above (under way) /  Phase 2 of 2: shop fit-out, day 1 of 4 /  Ground floor closed; the household upstairs by their own door /  Reserved £60,500, spent £38,675 (materials £24,200, labour £14,475), materials used £9,650
    Pause: Ok("Works at 4 Market Street paused; the ground floor stays closed, the household upstairs by their own door")
    Delegate resumes: Err("the parish's delegate cannot do that: building works is not one of its powers (it has school places, council homes and the prevention service)")
    Delegate begins: Err("the parish's delegate cannot authorize it: building works is not one of its powers (it has school places, council homes and the prevention service)")
    Resumed copy: Works 1: a shop below, rooms above (finished) /  Reserved £60,500, spent £60,500 (materials £24,200, labour £36,300), materials used £24,200, released £0, written off £0
    Cancelled copy: Ok("Works at 4 Market Street cancelled: their own door and stair stay; the ground floor is made good and back in use; spent £38,675, £21,825 released")
    Convert without their own door: Err("8 Market Street: the works would close the only way upstairs while the Dunn household live there: build their own door first, or rehouse them")
    With rehousing: Ok("Works begun at 8 Market Street: a shop below, rooms above (£60,500, 6 days of work)"); held Some("16 Market Street")
    Rehoused conversion: Works 2: a shop below, rooms above (finished) /  Reserved £60,500, spent £60,500 (materials £24,200, labour £36,300), materials used £24,200, released £0, written off £0
    Delegate with the power: Ok("Works begun at 6 Market Street: a two-storey rear extension (£72,000, 8 days of work)")
