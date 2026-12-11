# T-05 daily routine

- Fixture: t05-daily-routine v2
- Seed: 0xEC0005DA11E5
- Build: ec_headless 0.1.0 (6ee19b6, release, linux x86_64)
- Village built from a blank map with player commands; households invited, not scripted
- Final state hash: 2dd7bd5f1a9f5039
- Wall time: 1.72ms

| Result | Check | Detail |
|---|---|---|
| PASS | care rule holds every five minutes | 1728 samples, no young child left without an adult |
| PASS | parent wakes around 06:45 | Tom woke at 06:59 |
| PASS | child walked to breakfast club with the parent by 07:50 | Lily reached Village school 1 at 07:44 |
| PASS | parent at work by 08:30 | Tom reached the workshop at 07:52 |
| PASS | parent goes to the pub after work | Tom at the pub at 17:02 |
| PASS | grandparent collects the child at 15:15 and takes her home with them | Lily left school Some(("15:21", "walking to Cottage 3 with Joan Pryor")), reached Cottage 3 at 15:25 |
| PASS | parent collects the child from the grandparents after the pub | Lily left the Pryors' Some(("18:00", "walking to Village shop 1 with Tom Hartwell")) |
| PASS | they shop together on the way home | Tom and Lily at the shop at 18:06 / 18:06 |
| PASS | home by the evening | Lily's last arrival Some(("18:22", "Cottage 1")) |
| PASS | removed lane stops the grandparent, with a reason | Pryor exceptions: ["could not go to Village school 1: there is no walking route"] |
| PASS | replan: the parent collects from the after-school club instead | Lily left school Some(("17:11", "walking to Village shop 1 with Tom Hartwell")); Tom's notes ["plans changed: collecting Lily Hartwell from Village school 1 at 17:05"] |
| PASS | no pub when the parent has to collect | Tom at the pub at None |
| PASS | rebuilt lane: the grandparents collect again the next day | Lily at the Pryors' at Some("15:25") |
| PASS | Saturday: no school, no joinery | Saturday school None work None |
| PASS | invariants hold at the end | [] |

## Player actions

- Day 2 14:00 remove Mill Lane: Ok("removed Road 5; 1 place(s) can no longer be reached on foot")
- Day 2 21:00 rebuild Mill Lane: Ok("built Road 7: 180 m")

## Day 1, Monday

```
Tom Hartwell (34)
  00:09 at Cottage 1
  07:40 left Cottage 1: walking to Village school 1 with Lily Hartwell
  07:44 at Village school 1
  07:49 left Village school 1: going to work at Joiner's workshop 1
  07:52 at Joiner's workshop 1
  17:01 left Joiner's workshop 1: going out to Pub 1
  17:02 at Pub 1
  17:48 left Pub 1: collecting the children from Cottage 3
  17:55 at Cottage 3
  18:00 left Cottage 3: walking to Village shop 1 with Lily Hartwell
  18:06 at Village shop 1
  18:17 left Village shop 1: walking to Cottage 1 with Lily Hartwell
  18:22 at Cottage 1
Lily Hartwell (7)
  00:09 at Cottage 1
  07:40 left Cottage 1: walking to Village school 1 with Tom Hartwell
  07:44 at Village school 1
  15:21 left Village school 1: walking to Cottage 3 with Joan Pryor
  15:25 at Cottage 3
  18:00 left Cottage 3: walking to Village shop 1 with Tom Hartwell
  18:06 at Village shop 1
  18:17 left Village shop 1: walking to Cottage 1 with Tom Hartwell
  18:22 at Cottage 1
Joan Pryor (68)
  00:10 at Cottage 3
  10:01 left Cottage 3: going shopping at Village shop 1
  10:07 at Village shop 1
  10:22 left Village shop 1: going home to Cottage 3
  10:28 at Cottage 3
  15:10 left Cottage 3: collecting the children from Village school 1
  15:15 at Village school 1
  15:21 left Village school 1: walking to Cottage 3 with Lily Hartwell
  15:25 at Cottage 3
  19:46 left Cottage 3: going out to Pub 1
  19:52 at Pub 1
  22:04 left Pub 1: going home to Cottage 3
  22:10 at Cottage 3
Arthur Pryor (71)
  00:10 at Cottage 3
Priya Shah (44)
  00:05 at Village shop 1, flat above the shop
  06:54 left Village shop 1, flat above the shop: going to work at Village shop 1
  06:55 at Village shop 1
  19:01 left Village shop 1: going home to Village shop 1, flat above the shop
  19:01 at Village shop 1, flat above the shop
Dev Shah (46)
  00:05 at Village shop 1, flat above the shop
  07:53 left Village shop 1, flat above the shop: going to work at Village school 1
  07:54 at Village school 1
  16:01 left Village school 1: going home to Village shop 1, flat above the shop
  16:02 at Village shop 1, flat above the shop
Asha Shah (14)
  00:05 at Village shop 1, flat above the shop
  08:38 left Village shop 1, flat above the shop: going to school at Village school 1
  08:39 at Village school 1
  15:16 left Village school 1: going home to Village shop 1, flat above the shop
  15:17 at Village shop 1, flat above the shop
Frank Dawes (58)
  00:04 at Cottage 2
  09:43 left Cottage 2: going shopping at Village shop 1
  09:44 at Village shop 1
  10:00 left Village shop 1: going home to Cottage 2
  10:01 at Cottage 2
  10:54 left Cottage 2: going to work at Pub 1
  10:54 at Pub 1
  23:01 left Pub 1: going home to Cottage 2
  23:01 at Cottage 2
Sam Webb (45)
  00:07 at Cottage 4
  06:19 left Cottage 4: going to work at Carrier's yard 1
  06:24 at Carrier's yard 1
  15:31 left Carrier's yard 1: going shopping at Village shop 1
  15:32 at Village shop 1
  15:49 left Village shop 1: going home to Cottage 4
  15:51 at Cottage 4
  19:31 left Cottage 4: going out to Pub 1
  19:34 at Pub 1
  22:06 left Pub 1: going home to Cottage 4
  22:09 at Cottage 4
Ruth Webb (19)
  00:07 at Cottage 4
  07:49 left Cottage 4: going to work at Joiner's workshop 1
  07:54 at Joiner's workshop 1
  16:31 left Joiner's workshop 1: going home to Cottage 4
  16:35 at Cottage 4
  19:34 left Cottage 4: going out to Pub 1
  19:37 at Pub 1
  21:34 left Pub 1: going home to Cottage 4
  21:37 at Cottage 4
```

## Day 2, Tuesday

```
Tom Hartwell (34)
  07:40 left Cottage 1: walking to Village school 1 with Lily Hartwell
  07:44 at Village school 1
  07:49 left Village school 1: going to work at Joiner's workshop 1
  07:52 at Joiner's workshop 1
  15:09 ! plans changed: collecting Lily Hartwell from Village school 1 at 17:05
  17:01 left Joiner's workshop 1: collecting the children from Village school 1
  17:04 at Village school 1
  17:11 left Village school 1: walking to Village shop 1 with Lily Hartwell
  17:12 at Village shop 1
  17:28 left Village shop 1: walking to Cottage 1 with Lily Hartwell
  17:33 at Cottage 1
Lily Hartwell (7)
  07:40 left Cottage 1: walking to Village school 1 with Tom Hartwell
  07:44 at Village school 1
  17:11 left Village school 1: walking to Village shop 1 with Tom Hartwell
  17:12 at Village shop 1
  17:28 left Village shop 1: walking to Cottage 1 with Tom Hartwell
  17:33 at Cottage 1
Joan Pryor (68)
  10:09 left Cottage 3: going shopping at Village shop 1
  10:15 at Village shop 1
  10:30 left Village shop 1: going home to Cottage 3
  10:36 at Cottage 3
  15:09 ! could not go to Village school 1: there is no walking route
Arthur Pryor (71)
Priya Shah (44)
  06:54 left Village shop 1, flat above the shop: going to work at Village shop 1
  06:55 at Village shop 1
  19:01 left Village shop 1: going home to Village shop 1, flat above the shop
  19:01 at Village shop 1, flat above the shop
Dev Shah (46)
  07:53 left Village shop 1, flat above the shop: going to work at Village school 1
  07:54 at Village school 1
  16:01 left Village school 1: going home to Village shop 1, flat above the shop
  16:02 at Village shop 1, flat above the shop
Asha Shah (14)
  08:38 left Village shop 1, flat above the shop: going to school at Village school 1
  08:39 at Village school 1
  15:16 left Village school 1: going home to Village shop 1, flat above the shop
  15:17 at Village shop 1, flat above the shop
Frank Dawes (58)
  09:36 left Cottage 2: going shopping at Village shop 1
  09:37 at Village shop 1
  09:53 left Village shop 1: going home to Cottage 2
  09:54 at Cottage 2
  10:54 left Cottage 2: going to work at Pub 1
  10:54 at Pub 1
  23:01 left Pub 1: going home to Cottage 2
  23:01 at Cottage 2
Sam Webb (45)
  06:19 left Cottage 4: going to work at Carrier's yard 1
  06:46 at Carrier's yard 1
  15:31 left Carrier's yard 1: going shopping at Village shop 1
  15:32 at Village shop 1
  15:49 left Village shop 1: going home to Cottage 4
  15:51 at Cottage 4
Ruth Webb (19)
  07:49 left Cottage 4: going to work at Joiner's workshop 1
  07:54 at Joiner's workshop 1
  16:31 left Joiner's workshop 1: going home to Cottage 4
  16:35 at Cottage 4
  19:32 left Cottage 4: going out to Pub 1
  19:35 at Pub 1
  22:02 left Pub 1: going home to Cottage 4
  22:05 at Cottage 4
```

## Day 3, Wednesday

```
Tom Hartwell (34)
  07:40 left Cottage 1: walking to Village school 1 with Lily Hartwell
  07:44 at Village school 1
  07:49 left Village school 1: going to work at Joiner's workshop 1
  07:52 at Joiner's workshop 1
  17:01 left Joiner's workshop 1: going out to Pub 1
  17:02 at Pub 1
  17:48 left Pub 1: collecting the children from Cottage 3
  17:55 at Cottage 3
  18:00 left Cottage 3: walking to Village shop 1 with Lily Hartwell
  18:06 at Village shop 1
  18:17 left Village shop 1: walking to Cottage 1 with Lily Hartwell
  18:22 at Cottage 1
Lily Hartwell (7)
  07:40 left Cottage 1: walking to Village school 1 with Tom Hartwell
  07:44 at Village school 1
  15:21 left Village school 1: walking to Cottage 3 with Joan Pryor
  15:25 at Cottage 3
  18:00 left Cottage 3: walking to Village shop 1 with Tom Hartwell
  18:06 at Village shop 1
  18:17 left Village shop 1: walking to Cottage 1 with Tom Hartwell
  18:22 at Cottage 1
Joan Pryor (68)
  10:58 left Cottage 3: going shopping at Village shop 1
  11:04 at Village shop 1
  11:19 left Village shop 1: going home to Cottage 3
  11:25 at Cottage 3
  15:10 left Cottage 3: collecting the children from Village school 1
  15:15 at Village school 1
  15:21 left Village school 1: walking to Cottage 3 with Lily Hartwell
  15:25 at Cottage 3
Arthur Pryor (71)
Priya Shah (44)
  06:54 left Village shop 1, flat above the shop: going to work at Village shop 1
  06:55 at Village shop 1
  19:01 left Village shop 1: going home to Village shop 1, flat above the shop
  19:01 at Village shop 1, flat above the shop
Dev Shah (46)
  07:53 left Village shop 1, flat above the shop: going to work at Village school 1
  07:54 at Village school 1
  16:01 left Village school 1: going home to Village shop 1, flat above the shop
  16:02 at Village shop 1, flat above the shop
  19:45 left Village shop 1, flat above the shop: going out to Pub 1
  19:46 at Pub 1
  21:42 left Pub 1: going home to Village shop 1, flat above the shop
  21:43 at Village shop 1, flat above the shop
Asha Shah (14)
  08:38 left Village shop 1, flat above the shop: going to school at Village school 1
  08:39 at Village school 1
  15:16 left Village school 1: going home to Village shop 1, flat above the shop
  15:17 at Village shop 1, flat above the shop
Frank Dawes (59)
  09:49 left Cottage 2: going shopping at Village shop 1
  09:50 at Village shop 1
  10:53 left Village shop 1: going to work at Pub 1
  10:54 at Pub 1
  23:01 left Pub 1: going home to Cottage 2
  23:01 at Cottage 2
Sam Webb (45)
  06:19 left Cottage 4: going to work at Carrier's yard 1
  06:35 at Carrier's yard 1
  15:31 left Carrier's yard 1: going shopping at Village shop 1
  15:32 at Village shop 1
  15:49 left Village shop 1: going home to Cottage 4
  15:51 at Cottage 4
Ruth Webb (19)
  07:49 left Cottage 4: going to work at Joiner's workshop 1
  07:54 at Joiner's workshop 1
  16:31 left Joiner's workshop 1: going home to Cottage 4
  16:35 at Cottage 4
```

## Day 4, Thursday

```
Tom Hartwell (34)
  07:40 left Cottage 1: walking to Village school 1 with Lily Hartwell
  07:44 at Village school 1
  07:49 left Village school 1: going to work at Joiner's workshop 1
  07:52 at Joiner's workshop 1
  17:01 left Joiner's workshop 1: going out to Pub 1
  17:02 at Pub 1
  17:48 left Pub 1: collecting the children from Cottage 3
  17:55 at Cottage 3
  18:00 left Cottage 3: walking to Village shop 1 with Lily Hartwell
  18:06 at Village shop 1
  18:17 left Village shop 1: walking to Cottage 1 with Lily Hartwell
  18:22 at Cottage 1
Lily Hartwell (7)
  07:40 left Cottage 1: walking to Village school 1 with Tom Hartwell
  07:44 at Village school 1
  15:21 left Village school 1: walking to Cottage 3 with Joan Pryor
  15:25 at Cottage 3
  18:00 left Cottage 3: walking to Village shop 1 with Tom Hartwell
  18:06 at Village shop 1
  18:17 left Village shop 1: walking to Cottage 1 with Tom Hartwell
  18:22 at Cottage 1
Joan Pryor (68)
  10:21 left Cottage 3: going shopping at Village shop 1
  10:27 at Village shop 1
  10:42 left Village shop 1: going home to Cottage 3
  10:48 at Cottage 3
  15:10 left Cottage 3: collecting the children from Village school 1
  15:15 at Village school 1
  15:21 left Village school 1: walking to Cottage 3 with Lily Hartwell
  15:25 at Cottage 3
Arthur Pryor (71)
Priya Shah (44)
  06:54 left Village shop 1, flat above the shop: going to work at Village shop 1
  06:55 at Village shop 1
  19:01 left Village shop 1: going home to Village shop 1, flat above the shop
  19:01 at Village shop 1, flat above the shop
Dev Shah (46)
  07:53 left Village shop 1, flat above the shop: going to work at Village school 1
  07:54 at Village school 1
  16:01 left Village school 1: going home to Village shop 1, flat above the shop
  16:02 at Village shop 1, flat above the shop
Asha Shah (14)
  08:38 left Village shop 1, flat above the shop: going to school at Village school 1
  08:39 at Village school 1
  15:16 left Village school 1: going shopping at Village shop 1
  15:17 at Village shop 1
  15:28 left Village shop 1: going home to Village shop 1, flat above the shop
  15:28 at Village shop 1, flat above the shop
Frank Dawes (59)
  10:00 left Cottage 2: going shopping at Village shop 1
  10:01 at Village shop 1
  10:53 left Village shop 1: going to work at Pub 1
  10:54 at Pub 1
  23:01 left Pub 1: going home to Cottage 2
  23:01 at Cottage 2
Sam Webb (45)
  06:19 left Cottage 4: going to work at Carrier's yard 1
  06:24 at Carrier's yard 1
  15:31 left Carrier's yard 1: going shopping at Village shop 1
  15:32 at Village shop 1
  15:49 left Village shop 1: going home to Cottage 4
  15:51 at Cottage 4
  19:52 left Cottage 4: going out to Pub 1
  19:55 at Pub 1
  21:55 left Pub 1: going home to Cottage 4
  21:58 at Cottage 4
Ruth Webb (19)
  07:49 left Cottage 4: going to work at Joiner's workshop 1
  07:54 at Joiner's workshop 1
  16:31 left Joiner's workshop 1: going home to Cottage 4
  16:35 at Cottage 4
  19:33 left Cottage 4: going out to Pub 1
  19:36 at Pub 1
  22:12 left Pub 1: going home to Cottage 4
  22:15 at Cottage 4
```

## Day 5, Friday

```
Tom Hartwell (34)
  07:40 left Cottage 1: walking to Village school 1 with Lily Hartwell
  07:44 at Village school 1
  07:49 left Village school 1: going to work at Joiner's workshop 1
  07:52 at Joiner's workshop 1
  17:01 left Joiner's workshop 1: going out to Pub 1
  17:02 at Pub 1
  17:48 left Pub 1: collecting the children from Cottage 3
  17:55 at Cottage 3
  18:00 left Cottage 3: walking to Village shop 1 with Lily Hartwell
  18:06 at Village shop 1
  18:17 left Village shop 1: walking to Cottage 1 with Lily Hartwell
  18:22 at Cottage 1
Lily Hartwell (7)
  07:40 left Cottage 1: walking to Village school 1 with Tom Hartwell
  07:44 at Village school 1
  15:21 left Village school 1: walking to Cottage 3 with Joan Pryor
  15:25 at Cottage 3
  18:00 left Cottage 3: walking to Village shop 1 with Tom Hartwell
  18:06 at Village shop 1
  18:17 left Village shop 1: walking to Cottage 1 with Tom Hartwell
  18:22 at Cottage 1
Joan Pryor (68)
  10:37 left Cottage 3: going shopping at Village shop 1
  10:43 at Village shop 1
  10:58 left Village shop 1: going home to Cottage 3
  11:04 at Cottage 3
  15:10 left Cottage 3: collecting the children from Village school 1
  15:15 at Village school 1
  15:21 left Village school 1: walking to Cottage 3 with Lily Hartwell
  15:25 at Cottage 3
  19:57 left Cottage 3: going out to Pub 1
  20:03 at Pub 1
  21:50 left Pub 1: going home to Cottage 3
  21:56 at Cottage 3
Arthur Pryor (71)
  14:22 left Cottage 3: visiting Cottage 1
  14:26 at Cottage 1
  15:26 left Cottage 1: going home to Cottage 3
  15:30 at Cottage 3
  19:47 left Cottage 3: going out to Pub 1
  19:53 at Pub 1
  22:02 left Pub 1: going home to Cottage 3
  22:08 at Cottage 3
Priya Shah (44)
  06:54 left Village shop 1, flat above the shop: going to work at Village shop 1
  06:55 at Village shop 1
  19:01 left Village shop 1: going home to Village shop 1, flat above the shop
  19:01 at Village shop 1, flat above the shop
Dev Shah (46)
  07:53 left Village shop 1, flat above the shop: going to work at Village school 1
  07:54 at Village school 1
  16:01 left Village school 1: going home to Village shop 1, flat above the shop
  16:02 at Village shop 1, flat above the shop
Asha Shah (14)
  08:38 left Village shop 1, flat above the shop: going to school at Village school 1
  08:39 at Village school 1
  15:16 left Village school 1: going shopping at Village shop 1
  15:17 at Village shop 1
  15:28 left Village shop 1: going home to Village shop 1, flat above the shop
  15:28 at Village shop 1, flat above the shop
Frank Dawes (59)
  09:37 left Cottage 2: going shopping at Village shop 1
  09:38 at Village shop 1
  09:54 left Village shop 1: going home to Cottage 2
  09:55 at Cottage 2
  10:54 left Cottage 2: going to work at Pub 1
  10:54 at Pub 1
  23:01 left Pub 1: going home to Cottage 2
  23:01 at Cottage 2
Sam Webb (45)
  06:19 left Cottage 4: going to work at Carrier's yard 1
  06:46 at Carrier's yard 1
  15:31 left Carrier's yard 1: going shopping at Village shop 1
  15:32 at Village shop 1
  15:49 left Village shop 1: going home to Cottage 4
  15:51 at Cottage 4
Ruth Webb (19)
  07:49 left Cottage 4: going to work at Joiner's workshop 1
  07:54 at Joiner's workshop 1
  16:31 left Joiner's workshop 1: going home to Cottage 4
  16:35 at Cottage 4
  19:48 left Cottage 4: going out to Pub 1
  19:51 at Pub 1
  21:41 left Pub 1: going home to Cottage 4
  21:44 at Cottage 4
```

## Day 6, Saturday

```
Tom Hartwell (34)
  12:26 ! did not go to Village shop 1: stayed with Lily Hartwell
Lily Hartwell (7)
Joan Pryor (69)
  10:16 left Cottage 3: going shopping at Village shop 1
  10:22 at Village shop 1
  10:37 left Village shop 1: going home to Cottage 3
  10:43 at Cottage 3
  14:08 left Cottage 3: visiting Cottage 1
  14:12 at Cottage 1
  15:12 left Cottage 1: going home to Cottage 3
  15:16 at Cottage 3
Arthur Pryor (71)
  14:03 left Cottage 3: visiting Cottage 1
  14:07 at Cottage 1
  15:07 left Cottage 1: going home to Cottage 3
  15:11 at Cottage 3
  19:48 left Cottage 3: going out to Pub 1
  19:54 at Pub 1
  21:52 left Pub 1: going home to Cottage 3
  21:58 at Cottage 3
Priya Shah (44)
  06:54 left Village shop 1, flat above the shop: going to work at Village shop 1
  06:55 at Village shop 1
  19:01 left Village shop 1: going home to Village shop 1, flat above the shop
  19:01 at Village shop 1, flat above the shop
Dev Shah (46)
  09:43 left Village shop 1, flat above the shop: bought 1 at Village shop 1
  09:43 at Village shop 1
  09:59 left Village shop 1: going home to Village shop 1, flat above the shop
  09:59 at Village shop 1, flat above the shop
  19:42 left Village shop 1, flat above the shop: going out to Pub 1
  19:43 at Pub 1
  22:15 left Pub 1: going home to Village shop 1, flat above the shop
  22:16 at Village shop 1, flat above the shop
Asha Shah (14)
Frank Dawes (59)
  09:47 left Cottage 2: going shopping at Village shop 1
  09:48 at Village shop 1
  10:53 left Village shop 1: going to work at Pub 1
  10:54 at Pub 1
  23:01 left Pub 1: going home to Cottage 2
  23:01 at Cottage 2
Sam Webb (45)
  06:19 left Cottage 4: going to work at Carrier's yard 1
  06:24 at Carrier's yard 1
  15:31 left Carrier's yard 1: going home to Cottage 4
  15:35 at Cottage 4
Ruth Webb (19)
  10:57 left Cottage 4: going shopping at Village shop 1
  10:59 at Village shop 1
  11:15 left Village shop 1: going home to Cottage 4
  11:18 at Cottage 4
```
