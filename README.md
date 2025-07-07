# strandwright

Calculations for a ropewalk: making laid rope from fibre to finished coil, and saying what it
will hold. A rope is built in stages, yarns spun from fibre, strands formed from yarns and the
rope laid from strands, each stage twisted against the one before. strandwright follows those
stages: from a fibre, a size and a hardness of lay it sets up the yarns, the register plate,
the fore-turn and the lay, works out what the rope weighs and what it takes to make on a walk
of a given length, and builds up its breaking force from its yarns to set against the cordage
tables. It plans and schedules a ropery's order book, checks it, costs it, and keeps the log of
ropes in service.

It is a command line program written in Rust, with no network access and no data of its own
beyond its fibre catalogue.

## Building

```text
cargo build --release
./target/release/strandwright --help
```

Rust 1.84 or later. The tests run with `cargo test`.

## Quantities

Every quantity is written with its unit, and any common unit will do: `24 mm`, `3 in circ` for
a rope ordered by its girth, `120 fathom`, `3600 tex`, `300 ft/lb`, `40 tpm`, `5 kN`, `1 tonf`.
A bare number is refused. Reports are metric unless `--imperial` asks for inches round,
fathoms, pounds and pounds force, or an order book says `units = "imperial"`.

## A rope from its yarn up

```text
$ strandwright design --fibre manila --size "24 mm"
rope:           24.1 mm manila hawser laid, Z (right hand); yarn Z, strand S, rope Z
ordered:        24.0 mm, comes out +0.2%
hardness:       medium
yarn:           3600 tex, 34.3 tpm Z, surface 12.7 deg
yarns a strand: 28 (plate rings 1 + 4 + 9 + 14)
strand:         12.1 mm, 15.2 tpm S, yarns at 30.0 deg
lay:            3 strands at 32.0 deg, 66 mm a turn (2.75 diameters)
weight:         38.42 kg a 100 m, 84.31 kg a 120 fathom coil
yarn a metre:   106.7 m of yarn in each metre of rope
under load:     unlays under load; hold or seize both ends (torque 0.103 of tension times diameter)
looks:          well formed: the outer yarns run along the rope
```

The strength is built up from the yarns, stage by stage, and set against the tables; the lower
figure is the one used.

```text
$ strandwright strength --fibre manila --size "24 mm" --end "eye splice" --use lifting
24.1 mm manila hawser

step                                 share     force
84 yarns pulled straight                    74.00 kN
yarns lie at an angle in the strand  86.3%  63.86 kN
strands lie at an angle in the rope  71.9%  45.93 kN
yarns share the load unevenly        83.7%  38.43 kN

built up:       38.43 kN, 52% of the yarns
tables give:    36.17 kN for a manila hawser of this size
old girth rule: 29.40 kN
taken as:       36.17 kN, the lower

condition              keeps
through an eye splice    90%
breaks at 32.55 kN

use      factor  working load
lifting       7       4.65 kN
```

## On the walk

```text
$ strandwright walk --fibre hemp --size "24 mm" --walk "1000 ft"
rope:            23.8 mm hemp hawser
walk:            304.80 m (304.8 m)
rope made:       237.05 m (237.0 m)
contraction:     1.270 of yarn for each of rope, 78% of the walk comes out as rope
yarns drawn out: 81
yarn:            24689 m, 88.88 kg
fibre to buy:    98.76 kg, spinning waste 10%
rope weighs:     87.81 kg, 98.8% of the yarn
```

## An order book

An order book is a TOML file: the ropery, the fibre in its store and its orders. `new` writes
one to start from, with a note on every field; `examples/brackenholme.toml` is a heritage
ropery's book and `examples/saltcote.toml` a modern one in imperial units.

```text
$ strandwright plan examples/brackenholme.toml
7 runs of the 300.00 m walk

run  rope                   pieces                          laid  drawn out
1    24.1 mm manila hawser  BH-101/1                    220.73 m   284.07 m  15.93 m spare
2    24.1 mm manila hawser  BH-101/2                    220.73 m   284.07 m  15.93 m spare
3    24.0 mm hemp shroud    BH-102/1                     40.71 m    60.26 m  239.74 m spare
4    20.0 mm hemp hawser    BH-103/1 BH-103/2 BH-103/3  184.86 m   238.50 m  61.50 m spare
5    12.0 mm sisal hawser   BH-104/1 BH-104/2           200.50 m   243.52 m  56.48 m spare
6    12.0 mm sisal hawser   BH-104/3 BH-104/4           200.50 m   243.52 m  56.48 m spare
7    60.2 mm manila cable   BH-105/1                     50.00 m    75.60 m  224.40 m spare

fibre        yarn      fibre        held  to buy
manila  282.03 kg  313.36 kg  1200.00 kg    none
hemp     66.03 kg   73.37 kg   350.00 kg    none
sisal    36.82 kg   40.91 kg   500.00 kg    none
```

```text
$ strandwright check examples/saltcote.toml
         order  rule      finding
warning  SC-23  torque    a laid rope unlays under a hanging load (torque 0.101); fit a swivel or use a plaited rope
warning  SC-21  sunlight  polypropylene perishes in sunlight; ask for a stabilised or covered rope, and inspect it often

0 faults, 2 warnings
```

`check` exits 3 when it finds anything, so a script can stop on it; so do `plan`, `schedule`,
`cost`, `breaks` and `log` when they have something to look at.

## The order book's fields

The `[ropery]` table: `name`, `walk`, `end_waste`, `units`, `forming`, `laying`, `method`,
`spinners`, `spin_per_hour`, `hours`, `crew`, `wage`, `currency`, `overhead`, `margin`,
`tar_price`, `start`, `setup` and `closed`. Only `name` and `walk` are needed.

A `[[fibre]]` table names a fibre of the ropery's own: `name`, `like` (the catalogue fibre it
is like), and any of `tenacity`, `elongation`, `guide` and `note` from its own tests.

A `[[stock]]` table is fibre in the store: `fibre`, `held` and `price`.

An `[[order]]` table: `id`, `customer`, `fibre`, `size` and `length` are needed; then `count`,
`kind`, `hardness`, `lay`, `lay_angle`, `strand_angle`, `yarn`, `tarred`, `ends`, `eye`,
`due`, `load`, `use`, `floats` and `exposure`.

## Commands

| command | does |
|---|---|
| `fibres` | the fibre catalogue with strength, stretch and weathering |
| `fibre` | one fibre in full |
| `yarn` | a yarn's size, twist angle and strength, and its strongest twist |
| `measure` | read an existing rope's lay angle and hardness |
| `match` | set up a new rope to an old one's size and lay |
| `identify` | which fibre an unknown rope is, from its size and weight |
| `spin` | spinning yarn by hand on the walk or on a frame |
| `design` | set up a rope for an order: yarns, twists, lay and weight |
| `walk` | the rope a walk makes, the yarn and fibre it takes |
| `hooks` | turns of the forming and laying hooks, the sledge's travel, the time |
| `top` | the laying top's grooves and pace and the sledge's load |
| `tar` | the tar the yarn takes and what it costs in strength |
| `draw` | a cross section, side view or register plate as SVG |
| `strength` | built up from its yarns, against the tables, and at work |
| `stretch` | load against extension, energy, a caught fall |
| `size` | the smallest stock rope for a working load |
| `wet` | how much a rope draws up and swells when soaked |
| `weigh` | a rope's size from its weight, or the length in a weight |
| `compare` | every fibre side by side |
| `knots` | knots and splices and the strength they keep |
| `braid` | a braided or plaited rope beside a laid one |
| `splice` | the tucks and rope a splice takes, the length to cut |
| `grommet` | the strand a grommet takes and what the ring holds |
| `serve` | worming, parcelling and serving a length, and whippings |
| `coil` | the coil a length makes |
| `reel` | what a reel holds, layer by layer |
| `info` | summarise a book |
| `plan` | pack the orders into runs of the walk, total the fibre |
| `schedule` | when each run is spun and laid, which orders will be late |
| `cost` | what each order costs and what to charge |
| `quote` | price a rope at once from a ropery's book |
| `check` | anything that cannot be made as ordered |
| `report` | the whole book in Markdown |
| `new` | a starting order book |
| `breaks` | what a record of break tests shows |
| `log` | ropes in service: fit, to watch, or to cut up |
| `convert` | a quantity in another unit |
| `show` | a quantity in the report's units |
| `explain` | a word of the trade and how the sums treat it |
| `list` | the catalogues |
| `examples` | a worked example of every command |

`strandwright examples` prints a worked example of every one, and `strandwright explain` the
trade's words: lay, fore-turn, after-turn, register plate, take-up, obliquity and the rest.

## Exit codes

0 for an answer, 2 for an error, 3 for an answer with something to look at.

## Licence

MIT.
