# Content packs

Put `.ecpack` files here. In the game, Shift+B uses every pack in this folder; their buildings join
the B list. Check a pack before using it:

    cargo run --release -p ec_headless -- checkpack packs/my_pack.ecpack

`almshouses.ecpack` is a worked example. The format, the checks and what a pack can and cannot
define are in `docs/sections/t13_packs.md`.
