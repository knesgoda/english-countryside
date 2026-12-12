# Section 39: who owns the homes (gp044-tenure v1)

Build: ec_headless 0.1.0 (39007f4, release, linux x86_64). Wall time: 47.26ms.

GP-044 "Housing policies" (part 1): homes have owners. Council homes are let at social rent to households the market prices out; homes built by others are bought with a mortgage or outright, or let by landlords, and households take only what they can afford. The towns pay what jobs pay. Run it: `cargo run --release -p ec_headless -- tenure`.

## Checks: 19 of 19

- **PASS** a mortgage repays over its term: £200,000 at 4.70% over 25 years: £13,766.83 a year (£264.75 a week); still owed after 1 year £195,633.16, after 12 £131,687.53, after 25 £0 (floating point: 13766.84, 195633.16, 131687.54)
- **PASS** stamp duty at the 2025 rates: £247,371 first-time buyer: £0; £472,671 mover: £13,633.55; £247,371 mover: £2,447.42; £400,000 first-time buyer: £5,000; £600,000 first-time buyer: £20,000
- **PASS** who can take which home: a couple each on the median tenth (£92,643.20 a year together) with £20,000 saved and a mover's equity: a cottage, buy with a £313,486.55 mortgage; a lone worker on the living wage (£26,436.80 a year) with £3,000: a flat, nothing; a retired couple (£23,920 a year) who sold an average home: a cottage, nothing; a terrace house, buy outright
- **PASS** every home has an owner: 17 homes built after tenure was on; 17 lived in, every one owned or let by a landlord (17); no council homes; invariants: []
- **PASS** buyers and tenants within the rules: loans at most 4.5 times income, at least 10% of the price from their own money, stamp duty as due; tenants earning 30 times the monthly rent: 6 bought, 11 rented, 0 council lets; broken: []
- **PASS** payday: mortgages to the bank, rent to landlords: two paydays: mortgage payments £1,760.40, rent to landlords £7,869.86, rent to the parish £0 (the parish owns no homes); council tax still to the parish
- **PASS** the towns pay what jobs pay: 23 posts held, each in its holder's tenth of the pay spread, none below the living wage: Accountant (£29.94/h), Administrator (£16.90/h), Delivery driver (£14.46/h), Electrician (£19.45/h), Engineer (£25.62/h), Nurse (£22.27/h), Senior manager (£50.55/h), Shop worker (£12.71/h), Software developer (£36.40/h); wrong: []
- **PASS** owners keep their own homes up: Cottage 1 is kept up by the owners of its homes
- **PASS** saves, loads and replays: loaded hash 74539766c8fd118d = saved 74539766c8fd118d; a day on, f69662b79d0f858e = f69662b79d0f858e; tenure chunk present: true
- **PASS** the parish buys the flats for social rent: the parish bought 6 homes at Block of flats 1 to let at social rent; social rent grant £780,000 from Homes England (6 homes let at social rent, £130,000 each); public works £1,311,378 from the parish (parish now £394,584.70); 6 homes at £218,563 each = £1,311,378, Homes England grant £780,000 (£130,000 a home), the parish's share £531,378
- **PASS** council homes go to those the market prices out: 6 of 6 flats let; every council tenant could neither buy nor rent a flat on the market and had less than £16,000 put by: 4 bought, 7 rented, 6 council lets; broken: []
- **PASS** council rent to the parish: social rent paid to the parish over two paydays: £675
- **PASS** homes lived in are not for sale: buying Cottage 1: REFUSED Cottage 1 has no empty homes for sale: its homes are lived in
- **PASS** a village carries on as it was: homes have owners: the 17 standing now are council homes; homes built from now are sold or let by their builders; 17 households stay council tenants; Friday's rent to the parish £1,530 with tenure, £1,530 without
- **PASS** off unless switched on: a world without tenure saves no tenure chunk (true); without the regional economy: REFUSED homes need owners only once households bring their own savings and work (the regional economy is off)
- **PASS** priced out, and the panel says so: only retired people can come (no car can reach the street, no work in it); none can afford a cottage (£472,671, £1,672.30 a month), so all 3 stand empty; 2 terrace house(s) bought outright by retired households who sold up; the panel: "Priced out: nobody drawn to move in could buy Cottage 3 (detached, £472,671) or rent it (£1,672.30 a month)"
- **PASS** an owner's home is sold when they are gone: The Juby household (2) died: Block of flats 1, ground floor flat a sold for £218,563, less £180,458 still owed on the mortgage: £38,105 to the estate
- **PASS** the home goes back on the market: The Pennock household bought it
- **PASS** a young adult waits for a home they can afford: Stanley Daubeney (19, no work): "would like a home of their own; none is free"; then the parish bought 2 homes at Terrace pair 3 to let at social rent; social rent grant £260,000 from Homes England (2 homes let at social rent, £130,000 each); public works £494,742 from the parish (parish now £713,389.90); next night they moved to Terrace pair 3, left house, a council home

New village after 14 days: 6 bought (2 outright), 11 rented, 0 priced out, 10 households drawn again; stamp duty £22,270.91, equity brought £1,361,140

## Who took which home (the new village, 2026 money)

| Home | Kind | Household | How | Household income | Terms |
|---|---|---|---|---|---|
| Cottage 1 | detached | The Elsworth household | rented from a landlord | £122,033.60 a year (£122,033.60 from work); savings £22,371 | £385.91 a week (£1,672.30 a month) |
| Cottage 2 | detached | The Daubeney household | bought with a mortgage | £83,366.40 a year (£83,366.40 from work); savings £6,234 | £472,671 + stamp duty £13,633.55; equity £154,818, loan £327,252.55 (£433.20 a week) |
| Cottage 3 | detached | The Coombe household | rented from a landlord | £61,588.80 a year (£61,588.80 from work); savings £36,364 | £385.91 a week (£1,672.30 a month) |
| Cottage 4 | detached | The Bellamy household | rented from a landlord | £53,289.60 a year (£53,289.60 from work); savings £5,936 | £385.91 a week (£1,672.30 a month) |
| Cottage 5 | detached | The Pennock household | rented from a landlord | £151,465.60 a year (£151,465.60 from work); savings £6,675 | £385.91 a week (£1,672.30 a month) |
| Cottage 6 | detached | The Orchard household | rented from a landlord | £53,289.60 a year (£53,289.60 from work); savings £13,876 | £385.91 a week (£1,672.30 a month) |
| Village shop 1, flat above the shop | flat | The Lugg household | bought with a mortgage | £81,473.60 a year (£81,473.60 from work); savings £694 | £218,563 + stamp duty £1,871.26; equity £154,818, loan £65,616.26 (£86.86 a week) |
| Terrace pair 1, left house | terrace house | The Whitlock household | bought outright | £11,960 a year (£0 from work); savings £30,708 | £247,371 + stamp duty £2,447.42; equity £293,525, loan £0 (£0 a week) |
| Terrace pair 1, right house | terrace house | The Orchard household | rented from a landlord | £86,777.60 a year (£86,777.60 from work); savings £21,487 | £339.69 a week (£1,472 a month) |
| Terrace pair 2, left house | terrace house | The Pennock household | bought with a mortgage | £30,076.80 a year (£30,076.80 from work); savings £5,396 | £247,371 + stamp duty £2,447.42; equity £154,818, loan £91,604.42 (£121.26 a week) |
| Terrace pair 2, right house | terrace house | The Ashby household | rented from a landlord | £75,608 a year (£75,608 from work); savings £512 | £339.69 a week (£1,472 a month) |
| Block of flats 1, ground floor flat a | flat | The Juby household | bought with a mortgage | £81,473.60 a year (£81,473.60 from work); savings £40,105 | £218,563 + stamp duty £0; equity £0, loan £180,458 (£238.88 a week) |
| Block of flats 1, ground floor flat b | flat | The Lacey household | rented from a landlord | £53,289.60 a year (£53,289.60 from work); savings £16,084 | £331.50 a week (£1,436.53 a month) |
| Block of flats 1, first floor flat a | flat | The Coombe household | rented from a landlord | £53,289.60 a year (£53,289.60 from work); savings £825 | £331.50 a week (£1,436.53 a month) |
| Block of flats 1, first floor flat b | flat | The Ashby household | rented from a landlord | £53,289.60 a year (£53,289.60 from work); savings £7,884 | £331.50 a week (£1,436.53 a month) |
| Block of flats 1, second floor flat a | flat | The Whitlock household | rented from a landlord | £62,275.20 a year (£62,275.20 from work); savings £422 | £331.50 a week (£1,436.53 a month) |
| Block of flats 1, second floor flat b | flat | The Coombe household | bought outright | £23,920 a year (£0 from work); savings £28,290 | £218,563 + stamp duty £1,871.26; equity £293,525, loan £0 (£0 a week) |

## Council tenants (the parish bought the flats)

| Home | Household | Household income | Rent |
|---|---|---|---|
| Block of flats 1, ground floor flat a | The Bramley household | £26,436.80 a year (£26,436.80 from work); savings £913 | £75 a week |
| Block of flats 1, first floor flat b | The Ingram household | £26,436.80 a year (£26,436.80 from work); savings £3,316 | £75 a week |
| Block of flats 1, first floor flat a | The Juby household | £26,436.80 a year (£26,436.80 from work); savings £4,288 | £75 a week |
| Block of flats 1, second floor flat b | The Fairbairn household | £30,076.80 a year (£30,076.80 from work); savings £636 | £75 a week |
| Block of flats 1, second floor flat a | The Ashby household | £11,960 a year (£0 from work); savings £517 | £75 a week |
| Block of flats 1, ground floor flat b | The Ellery household | £26,436.80 a year (£26,436.80 from work); savings £5,231 | £75 a week |

## Village panel

- Homes: 6 owned (4 with a mortgage), 11 let privately, 0 council homes (0 empty), 0 for sale or to let
- To buy: a cottage £472,671, a terrace house £247,371, a flat £218,563; to rent: £1,672.30, £1,472, £1,436.53 a month; council rent from £75.00 a week
- Since homes had owners: 6 bought (2 outright), 11 let privately, 0 council lets, 0 sold, 0 priced out; mortgages paid £1,760.40, private rent £7,869.86, stamp duty £22,270.91
- Latest: The Coombe household bought Block of flats 1, second floor flat b for £218,563 outright

## Household panels

- The Elsworth household: Rents Cottage 1 from a landlord: £385.91 a week
- The Daubeney household: Owns Cottage 2 with a mortgage: £433.20 a week, £327,252.55 still owed of £327,252.55
- The Coombe household: Rents Cottage 3 from a landlord: £385.91 a week
- The Bellamy household: Rents Cottage 4 from a landlord: £385.91 a week

## Messages

- Council homes: the parish bought 6 homes at Block of flats 1 to let at social rent; social rent grant £780,000 from Homes England (6 homes let at social rent, £130,000 each); public works £1,311,378 from the parish (parish now £394,584.70)

State hash (new village): 74539766c8fd118d
