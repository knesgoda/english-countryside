# Section 82: painting the ground (GP-008)

Build ec_headless 0.1.0 (0bdaf60, release, linux x86_64), 19.42ms. 7/7 checks pass.

- [x] A cobbled square, painted and taken back as one build: painted 960 m² of cobbles; one undo lifts all 960 m²; 1.0 ms
- [x] Paint keeps out of the road and from under buildings, saying so: painted 131 m² of cobbles; 41 m² left out: 32 m² in the road (Road 1), 9 m² under Cottage 2
- [x] Cobbles, gravel, brick, paving, mud and grass, all on one lane: 2001 m² of grass, 144 m² of mud, 146 m² of gravel, 283 m² of paving slabs, 34 m² of brick paviours, 958 m² of cobbles; the gravel drive: painted 146 m² of gravel; 10 m² left out: 10 m² in the road (Road 1)
- [x] Hard surfaces keep off ground too steep for them: a mound's flank at 1 in 6: gravel "nowhere there can take gravel: 1 m² left out: 1 m² too steep for gravel (1 in 8)"; cobbles and grass laid
- [x] Natural ground lifts the paint back off: lifted 2145 m² back to natural ground (780 m² was natural ground already)
- [x] A save and the journal give the same world: 3566 m² painted, saved in rows (186 lines); loaded true, replayed true
- [x] In Management the council pays by the square metre that changes: 960 m² of cobbles laid: £172,800; lifting ground that is not painted costs nothing (£15 a m² where it is)

## What the game says

- painted 131 m² of cobbles; 41 m² left out: 32 m² in the road (Road 1), 9 m² under Cottage 2
- painted 146 m² of gravel; 10 m² left out: 10 m² in the road (Road 1)

## Prices (2026, laid, per m²; tuning values in UK installer ranges)

- natural ground: £15
- grass: £18
- mud: £8
- gravel: £45, on ground up to 1 in 8
- paving slabs: £110, on ground up to 1 in 10
- brick paviours: £95, on ground up to 1 in 8
- cobbles: £180, on ground up to 1 in 4
