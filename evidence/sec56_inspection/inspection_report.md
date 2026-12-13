# Section 56: streets inspected, the wildlife journal at G3 (T-34)

Build ec_headless 0.1.0 (b60e6ca, release, linux x86_64), 242.91ms. 6/6 checks pass.

- [x] every street, footpath and lane in the seed-52 region has a panel: its name and kind, its length, what is at each end and who may use it: 667 ways, 346 of them on a named road; 0 without a whole panel
- [x] a zoned street's panel lists its addresses, numbers as the plots have them: Addresses: 1 to 36 Market Street (22 plots, 19 built)
- [x] a street closed for works says why first (cause before metric), and that nobody can use it until then: Resurfacing: Market Street closed until Day 1 16:00 | Closed for works: Resurfacing, until Day 1 16:00 | Market Street (a street) | ROAD-0000 has 20 pieces; this one (E-0002) is 33 m long | One end: carries on into one more piece | The other end: meets 2 other ways | Open to: nobody now | Speed limit: 30 mph | Addresses: 1 to 36 Market Street (22 plots, 19 built)
- [x] when the works end the panel no longer says it is closed: Market Street (a street) | ROAD-0000 has 20 pieces; this one (E-0002) is 33 m long | One end: carries on into one more piece | The other end: meets 2 other ways | Open to: on foot, handcarts, cars and vans | Speed limit: 30 mph | Addresses: 1 to 36 Market Street (22 plots, 19 built) | Surface: wet
- [x] a click 3 m beside a street picks it; 30 m off, no street is picked: 3 m: Some(EdgeId(2)); 30 m: None
- [x] T-34: two foxes, a hedgehog and a badger named, two foxes with the same name, one renamed keeping its id; after a save, reload and a day on, the journal holds the same animals under the same names: 4 named (ANI-0000, ANI-0001, ANI-0018, ANI-0005); same name twice: 2; journal after a day: Rusty (ANI-0000), Rusty the younger (ANI-0001), Spike (ANI-0018), Brock (ANI-0005)

## Seed 52: E-0001

```
Fore Street (a street)
ROAD-0000 has 43 pieces; this one (E-0001) is 8 m long
One end: carries on into one more piece
The other end: carries on into one more piece
Open to: on foot, handcarts, cars and vans
Speed limit: 30 mph
Addresses: 1 to 42 Fore Street (36 plots, 36 built)
```

## Market Street, open

```
Market Street (a street)
ROAD-0000 has 20 pieces; this one (E-0002) is 33 m long
One end: carries on into one more piece
The other end: meets 2 other ways
Open to: on foot, handcarts, cars and vans
Speed limit: 30 mph
Addresses: 1 to 36 Market Street (22 plots, 19 built)
```

## Market Street, closed for works

```
Closed for works: Resurfacing, until Day 1 16:00
Market Street (a street)
ROAD-0000 has 20 pieces; this one (E-0002) is 33 m long
One end: carries on into one more piece
The other end: meets 2 other ways
Open to: nobody now
Speed limit: 30 mph
Addresses: 1 to 36 Market Street (22 plots, 19 built)
```

## Wildlife journal after the reload

```
Wildlife journal: 4 animals, 4 followed
Rusty fox (ANI-0000): in its earth since Day 3 06:51 (cannot be seen); last seen Day 3 06:51 at (-359 m, 55 m)
Rusty the younger fox (ANI-0001): in its earth since Day 3 06:43 (cannot be seen); last seen Day 3 06:43 at (-359 m, 55 m)
Spike hedgehog (ANI-0018): in its nest since Day 3 06:03 (cannot be seen); last seen Day 3 06:03 at (-340 m, -60 m), 10 m from Road 11
Brock badger (ANI-0005): in its sett since Day 3 06:06 (cannot be seen); last seen Day 3 06:06 at (418 m, -118 m)
```
