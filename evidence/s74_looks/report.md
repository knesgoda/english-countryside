# Section 74: each building its own (register L1: colours, mirroring, protection)

Build ec_headless 0.1.0 (7205335, release, linux x86_64), 1.84s. 10/10 checks pass.

- [x] Every building shows colours that suit what it is made of: seed 52: 316 buildings, every colour as built from its own part's palette: yes; 5 kinds of walls and roof; 307 homes' doors in 6 colours, the most common on 19% (allowed 30%); made again from the seed, the same looks: yes; nothing chosen yet, nothing kept: yes
- [x] Painting a council home is priced, paid and written into its record: 2 Market Street in Management: front door: Oxford blue (£225 paid by the council); window frames: black (£1,500 paid by the council); walls: buff brick (£2,304 paid by the council); roof: green slate (£12,903.22 paid by the council); door £225 a door, windows £150 each (10 windows), brick tint £16 a m² (144 m²); the roof part renewed (0 to 1 times); 4 lines in its record
- [x] Colours that do not suit, and buildings the council does not keep, are refused: cream on brick: refused, "cream is not a colour for 2 Market Street's walls: it can be red brick, orange-red brick, brown brick, buff brick, blue-grey brick"; clay tile on a slate roof: refused, "red clay tile is not a colour for 2 Market Street's roof: it can be blue-grey slate, purple-grey slate, green slate"; a home its household owns: refused, "the owners of its homes keep 26 Market Street: in Management only they could repaint it"; a stone cottage's walls: refused, "Cottage 1's walls are stone: stone keeps its own colour"; a rendered semi in Creative: painted Suffolk pink, £4,380 at £30 a m² (yes)
- [x] A protected building keeps its look and is changed only by you: two council houses painted (mustard door, purple-grey slate roof), their windows, doors and roofs worn out, one protected, the night survey run: the unprotected one renewed in the usual colours (yes: door white, roof blue-grey slate), the protected one like for like (yes: door mustard, roof purple-grey slate); a delegate starting works on a protected house: refused, "1 Market Street is protected: only you can change it, not a delegate"; you: refused, "1 Market Street is protected: lift its protection to start works there"; painting it: refused, "1 Market Street is protected: its look is kept as it is (override to repaint it anyway, or lift the protection)"; with the override: painted, the override in its history; protection lifted, works begin: yes
- [x] Buildings that are not the same both ways round can be built mirrored: Village shop: built mirrored, every door the other side; Pub: built mirrored, every door the other side; Corner shop: built mirrored, every door the other side; 18 catalogue buildings are the same both ways round and refused (the terrace pair: refused, "Terrace pair is the same both ways round: nothing to mirror"); lived in for two days, every check holds: yes
- [x] Looks are saved small and come back the same: seed 52 with 100 doors painted and one building protected: opened the same; the looks part is 11722 bytes (budget 40000) of 475 KB; a damaged one (an unknown colour) is refused; a world with nothing chosen saves no looks part: yes
- [x] The journal paints, protects and mirrors the same again: a village painted, protected and a pub built mirrored, played again from its journal on a blank map: the same looks and the same world: yes
- [x] Protecting buildings changes nothing else: seed 52 with 64 buildings protected and its twin with none, both lived in for two days: every part of the world but the looks, the journal and the buildings' records is the same (a4a710184f92d384 / a4a710184f92d384)
- [x] The panels say how a building looks and whether it is protected: Look: front door Oxford blue; window frames black; walls buff brick; roof green slate | Last change: 2 Market Street re-roofed in green slate (was blue-grey slate) (Spring 2026), £12,903.22 | Look: front door mustard; window frames white; walls orange-red brick; roof purple-grey slate | Protected: kept as it is, changed only by you | Last change: protected by you: upkeep keeps its look like for like, and nothing changes it without you (Spring 2026) | Record: new windows and doors, in the usual colours
- [x] Quick and small (this container): one building's look, read 1580 times over seed 52: 557 ns (budget 20000); 31 colours in the palettes

## Seed 52 as built

| Walls and roof | Buildings |
|---|---|
| walls brick; roof clay tiles | 22 |
| walls brick; roof slate | 180 |
| walls not on record; roof no pitched roof on record | 3 |
| walls stone; roof slate | 104 |
| walls stone; roof stone slate | 7 |

| Front door (homes) | Homes |
|---|---|
| Oxford blue | 46 |
| black | 60 |
| deep green | 49 |
| natural oak | 52 |
| pillar-box red | 50 |
| white | 50 |

## The palettes

| Colour | Suits |
|---|---|
| black | front doors, window frames |
| white | front doors, window frames, rendered walls |
| Oxford blue | front doors |
| deep green | front doors, window frames |
| pillar-box red | front doors |
| burgundy | front doors |
| cream | front doors, window frames, rendered walls |
| sage | front doors, rendered walls |
| pale grey | front doors, window frames, rendered walls |
| natural oak | front doors, window frames |
| mustard | front doors |
| duck-egg blue | front doors |
| anthracite grey | window frames |
| Suffolk pink | rendered walls |
| ochre | rendered walls |
| red brick | brick walls (tinted) |
| orange-red brick | brick walls (tinted) |
| brown brick | brick walls (tinted) |
| buff brick | brick walls (tinted) |
| blue-grey brick | brick walls (tinted) |
| blue-grey slate | slate roofs |
| purple-grey slate | slate roofs |
| green slate | slate roofs |
| buff stone slate | stone slate roofs |
| grey stone slate | stone slate roofs |
| red clay tile | clay tile roofs |
| brindle clay tile | clay tile roofs |
| dark clay tile | clay tile roofs |
| grey concrete tile | concrete tile roofs |
| brown concrete tile | concrete tile roofs |
| red concrete tile | concrete tile roofs |

## What the panels say

- Look: front door Oxford blue; window frames black; walls buff brick; roof green slate
- Last change: 2 Market Street re-roofed in green slate (was blue-grey slate) (Spring 2026), £12,903.22
- Look: front door mustard; window frames white; walls orange-red brick; roof purple-grey slate
- Protected: kept as it is, changed only by you
- Last change: protected by you: upkeep keeps its look like for like, and nothing changes it without you (Spring 2026)
- Record: new windows and doors, in the usual colours
