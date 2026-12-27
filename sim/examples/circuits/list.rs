//! The twelve circuits.

use racing_sim::track::scenery::Side::{Left, Right};
use racing_sim::track::{Difficulty, Theme};

use crate::draw::Circuit;

pub fn all() -> Vec<Circuit> {
    vec![
        marina(),
        sequoia(),
        mesa(),
        polaris(),
        zephyr(),
        boulevard(),
        vulcan(),
        cascade(),
        abyss(),
        halo(),
        tempest(),
        summit(),
    ]
}

fn marina() -> Circuit {
    Circuit::new(
        "marina",
        "Marina",
        Theme::Harbor,
        Difficulty::Easy,
        78.0,
        "Marina: a container port at dusk, the circuit to learn drifting on. Long open bends around \
         the basins, nearly flat, wide enough to be late, and one arched bridge over the harbor \
         mouth.",
    )
    .bank(8.0)
    .straight(260.0).height(6.0).pad(-18.0)
    .left(70.0, 255.0).height(6.0)
    .right(60.0, 240.0).height(6.0).gate()
    .left(100.0, 220.0).height(8.0)
    .straight(160.0).crest(26.0).height(8.0)
    .right(70.0, 220.0).height(6.0)
    .left(90.0, 240.0).height(6.0).gate()
    .left(80.0, 205.0).height(10.0)
    .right(50.0, 255.0).height(6.0)
    .left(60.0, 220.0).height(12.0)
    .right(60.0, 230.0).height(6.0)
    .left(110.0, 215.0).height(6.0).gate()
    .right(30.0, 270.0).height(12.0)
    .left(120.0, 230.0).height(6.0)
    .straight(160.0)
}

fn sequoia() -> Circuit {
    Circuit::new(
        "sequoia",
        "Sequoia",
        Theme::Forest,
        Difficulty::Easy,
        70.0,
        "Sequoia: a road thrown over the hills of a forest of giant trees. It climbs or dives all \
         the way round, one drift swung into the next, and the crests let go of the car.",
    )
    .bank(12.0)
    .straight(240.0)
    .height(20.0)
    .right(90.0, 225.0)
    .crest(40.0)
    .height(28.0)
    .left(70.0, 215.0)
    .height(54.0)
    .gate()
    .right(100.0, 205.0)
    .crest(70.0)
    .height(48.0)
    .left(60.0, 225.0)
    .height(66.0)
    .right(80.0, 215.0)
    .height(38.0)
    .gate()
    .left(80.0, 205.0)
    .crest(22.0)
    .height(44.0)
    .right(110.0, 215.0)
    .crest(60.0)
    .height(34.0)
    .gate()
    .left(80.0, 215.0)
    .height(52.0)
    .right(80.0, 210.0)
    .crest(36.0)
    .height(40.0)
    .left(40.0, 250.0)
    .height(18.0)
    .right(130.0, 205.0)
    .crest(38.0)
    .height(14.0)
    .left(60.0, 235.0)
    .height(28.0)
    .right(160.0, 215.0)
    .height(20.0)
    .straight(160.0)
}

fn mesa() -> Circuit {
    Circuit::new(
        "mesa",
        "Mesa",
        Theme::Canyon,
        Difficulty::Easy,
        72.0,
        "Mesa: great bowls cut in the rock of a canyon, banked so high that the car is held in \
         them, tied together by quick changes of side under the arches.",
    )
    .bank(24.0)
    .straight(260.0)
    .height(12.0)
    .left(180.0, 235.0)
    .crest(20.0)
    .height(30.0)
    .gate()
    .straight(120.0)
    .pad(16.0)
    .right(120.0, 215.0)
    .height(40.0)
    .left(200.0, 225.0)
    .crest(26.0)
    .height(16.0)
    .gate()
    .right(90.0, 225.0)
    .height(30.0)
    .left(110.0, 215.0)
    .height(44.0)
    .right(80.0, 225.0)
    .height(30.0)
    .gate()
    .left(100.0, 215.0)
    .height(20.0)
    .right(100.0, 215.0)
    .height(26.0)
    .left(160.0, 235.0)
    .crest(20.0)
    .height(12.0)
    .straight(160.0)
}

fn polaris() -> Circuit {
    Circuit::new(
        "polaris",
        "Polaris",
        Theme::Ice,
        Difficulty::Easy,
        104.0,
        "Polaris: the widest road of all, over a frozen lake under the northern lights. Room for \
         any line, from the inside of a bend to the boosts lying far out on its other side.",
    )
    .bank(5.0)
    .straight(280.0)
    .height(5.0)
    .left(60.0, 270.0)
    .pad(-36.0)
    .height(5.0)
    .right(60.0, 245.0)
    .pad(36.0)
    .height(5.0)
    .gate()
    .left(120.0, 230.0)
    .pad(-38.0)
    .height(12.0)
    .right(100.0, 220.0)
    .pad(38.0)
    .height(5.0)
    .left(140.0, 230.0)
    .pad(-38.0)
    .height(5.0)
    .gate()
    .right(60.0, 255.0)
    .height(9.0)
    .left(90.0, 240.0)
    .pad(-36.0)
    .height(5.0)
    .right(90.0, 240.0)
    .height(12.0)
    .left(130.0, 230.0)
    .height(5.0)
    .gate()
    .right(50.0, 260.0)
    .pad(36.0)
    .height(5.0)
    .left(180.0, 220.0)
    .height(5.0)
    .straight(180.0)
}

fn zephyr() -> Circuit {
    Circuit::new(
        "zephyr",
        "Zephyr",
        Theme::Sky,
        Difficulty::Easy,
        74.0,
        "Zephyr: islands floating over a sea of clouds, a short hop between one and the next. The \
         road is always a little lower on the other side, then climbs back in one long spiral.",
    )
    .bank(10.0)
    .straight(220.0)
    .height(60.0)
    .right(80.0, 230.0)
    .height(66.0)
    .halfway()
    .straight(190.0)
    .gap(22.0)
    .height(58.0)
    .left(50.0, 240.0)
    .height(54.0)
    .right(100.0, 215.0)
    .height(58.0)
    .halfway()
    .straight(190.0)
    .gap(30.0)
    .height(48.0)
    .left(80.0, 215.0)
    .height(44.0)
    .right(120.0, 215.0)
    .height(50.0)
    .halfway()
    .straight(190.0)
    .gap(26.0)
    .height(40.0)
    .left(60.0, 225.0)
    .height(40.0)
    .right(140.0, 215.0)
    .height(52.0)
    .left(80.0, 215.0)
    .height(44.0)
    .right(80.0, 215.0)
    .height(50.0)
    .left(40.0, 260.0)
    .height(58.0)
    .right(150.0, 225.0)
    .height(62.0)
    .straight(180.0)
}

fn boulevard() -> Circuit {
    Circuit::new(
        "boulevard",
        "Boulevard",
        Theme::City,
        Difficulty::Medium,
        66.0,
        "Boulevard: the avenues of a great city after the rain. Square corners one after the other, \
         to be thrown into early, and an overpass across the avenue driven a minute before.",
    )
    .square()
    .bank(6.0)
    .straight(200.0).height(6.0)
    .left(90.0, 190.0).height(6.0)
    .straight(80.0)
    .left(90.0, 190.0).height(8.0).gate()
    .straight(40.0)
    .right(90.0, 185.0).height(12.0)
    .left(90.0, 185.0).height(29.0)
    .straight(40.0)
    .right(90.0, 180.0).height(38.0).gate()
    .right(90.0, 180.0).height(42.0)
    .straight(160.0).height(44.0)
    .left(90.0, 185.0).height(30.0)
    .left(90.0, 185.0).height(10.0).gate()
    .straight(60.0)
    .left(90.0, 180.0).height(6.0)
    .straight(60.0)
    .right(90.0, 180.0).height(8.0).gate()
    .left(90.0, 185.0).height(6.0)
    .straight(60.0)
    .left(90.0, 190.0).height(6.0)
    .straight(160.0)
}

fn vulcan() -> Circuit {
    Circuit::new(
        "vulcan",
        "Vulcan",
        Theme::Forge,
        Difficulty::Medium,
        68.0,
        "Vulcan: a foundry hung over the lava of a volcano. Chicanes between the furnaces, the road \
         pinched to half its width where they leave the least room, and a drop to the fire.",
    )
    .bank(10.0)
    .straight(230.0).height(40.0)
    .left(45.0, 240.0).height(40.0)
    .right(90.0, 195.0).height(34.0)
    .left(90.0, 195.0).height(38.0).gate()
    .right(60.0, 215.0).height(44.0)
    .straight(140.0).pinch(60.0, 34.0)
    .left(150.0, 205.0).height(24.0)
    .right(75.0, 195.0).height(16.0).gate()
    .left(75.0, 195.0).height(14.0)
    .straight(140.0).pinch(60.0, 34.0)
    .right(80.0, 200.0).height(22.0)
    .left(140.0, 200.0).height(34.0).gate()
    .right(70.0, 195.0).height(46.0)
    .left(100.0, 195.0).height(52.0)
    .right(60.0, 205.0).height(46.0)
    .left(195.0, 215.0).height(40.0)
    .straight(150.0)
}

fn cascade() -> Circuit {
    Circuit::new(
        "cascade",
        "Cascade",
        Theme::Dam,
        Difficulty::Medium,
        66.0,
        "Cascade: along the crest of a dam, then down its valley from one hairpin to the next, a \
         hundred meters lower in twenty seconds, and back up beside the falls.",
    )
    .bank(16.0)
    .straight(360.0)
    .height(120.0)
    .pad(0.0)
    .right(100.0, 240.0)
    .height(116.0)
    .right(80.0, 205.0)
    .height(98.0)
    .gate()
    .left(170.0, 185.0)
    .height(74.0)
    .right(170.0, 185.0)
    .height(48.0)
    .left(150.0, 190.0)
    .height(26.0)
    .gate()
    .right(110.0, 205.0)
    .height(18.0)
    .left(60.0, 215.0)
    .height(18.0)
    .right(120.0, 205.0)
    .height(34.0)
    .gate()
    .left(60.0, 205.0)
    .height(56.0)
    .right(100.0, 200.0)
    .height(84.0)
    .left(50.0, 225.0)
    .height(104.0)
    .right(170.0, 215.0)
    .height(118.0)
    .straight(180.0)
}

fn abyss() -> Circuit {
    Circuit::new(
        "abyss",
        "Abyss",
        Theme::Abyss,
        Difficulty::Medium,
        66.0,
        "Abyss: tubes and domes at the bottom of the sea. A corkscrew winds down over itself into \
         the trench, and the way out weaves between the wrecks.",
    )
    .bank(18.0)
    .straight(230.0)
    .height(70.0)
    .left(330.0, 225.0)
    .crest(52.0)
    .height(34.0)
    .gate()
    .right(120.0, 200.0)
    .height(24.0)
    .left(90.0, 195.0)
    .height(16.0)
    .right(150.0, 195.0)
    .height(20.0)
    .gate()
    .left(100.0, 195.0)
    .height(12.0)
    .right(100.0, 195.0)
    .height(24.0)
    .left(140.0, 205.0)
    .height(38.0)
    .gate()
    .right(70.0, 200.0)
    .height(50.0)
    .left(80.0, 205.0)
    .height(58.0)
    .right(60.0, 215.0)
    .height(66.0)
    .left(120.0, 225.0)
    .height(70.0)
    .straight(150.0)
}

fn halo() -> Circuit {
    Circuit::new(
        "halo",
        "Halo",
        Theme::Orbit,
        Difficulty::Medium,
        84.0,
        "Halo: a station in orbit, its road broken from one ring to the next. The long curves are \
         made to be hopped, faster than any drift, over the holes between two rings and along the \
         plates standing on their outside; the hub in between is for drifting.",
    )
    .bank(8.0)
    .straight(400.0)
    .height(30.0)
    .left(70.0, 900.0)
    .height(38.0)
    .gap_at(0.4, 60.0)
    .plate(Right, 12.0)
    .right(40.0, 800.0)
    .height(30.0)
    .gap_at(0.6, 70.0)
    .gate()
    .left(90.0, 850.0)
    .height(44.0)
    .gap_at(0.3, 60.0)
    .right(45.0, 800.0)
    .height(34.0)
    .gap_at(0.5, 80.0)
    .gate()
    .left(85.0, 900.0)
    .height(42.0)
    .gap_at(0.35, 70.0)
    .plate(Right, 12.0)
    .straight(160.0)
    .height(38.0)
    .gate()
    .left(90.0, 200.0)
    .height(32.0)
    .right(100.0, 195.0)
    .height(24.0)
    .left(120.0, 195.0)
    .height(18.0)
    .gate()
    .right(80.0, 200.0)
    .height(24.0)
    .left(110.0, 200.0)
    .height(30.0)
    .right(60.0, 210.0)
    .height(34.0)
    .gate()
    .left(120.0, 210.0)
    .height(30.0)
    .straight(260.0)
}

fn tempest() -> Circuit {
    Circuit::new(
        "tempest",
        "Tempest",
        Theme::Storm,
        Difficulty::Hard,
        72.0,
        "Tempest: rigs at sea in a storm. The road breaks off five times over the waves, the wind \
         has taken the walls of the worst bends, and nothing waits for the car to be straight.",
    )
    .bank(12.0)
    .straight(230.0)
    .height(40.0)
    .left(80.0, 190.0)
    .height(44.0)
    .right(110.0, 180.0)
    .height(36.0)
    .halfway()
    .straight(220.0)
    .gap(60.0)
    .height(32.0)
    .left(140.0, 185.0)
    .height(26.0)
    .open(Left)
    .right(90.0, 175.0)
    .height(34.0)
    .left(70.0, 180.0)
    .height(40.0)
    .halfway()
    .straight(230.0)
    .gap(80.0)
    .height(30.0)
    .right(130.0, 180.0)
    .height(24.0)
    .left(160.0, 180.0)
    .height(36.0)
    .open(Left)
    .straight(180.0)
    .gap(50.0)
    .height(42.0)
    .gate()
    .right(80.0, 175.0)
    .height(48.0)
    .left(120.0, 180.0)
    .height(38.0)
    .right(100.0, 180.0)
    .height(28.0)
    .halfway()
    .straight(230.0)
    .gap(90.0)
    .height(24.0)
    .left(170.0, 185.0)
    .height(32.0)
    .right(60.0, 190.0)
    .height(40.0)
    .left(190.0, 190.0)
    .height(40.0)
    .straight(170.0)
}

fn summit() -> Circuit {
    Circuit::new(
        "summit",
        "Summit",
        Theme::Summit,
        Difficulty::Hard,
        65.0,
        "Summit: the narrowest road, to the top of a mountain and back down its other face. \
         Hairpins with nothing on the outside, two hundred meters of climb, and a leap off the \
         peak.",
    )
    .bank(22.0)
    .straight(220.0)
    .height(20.0)
    .right(70.0, 211.0)
    .height(30.0)
    .left(160.0, 186.0)
    .height(52.0)
    .gate()
    .right(170.0, 181.0)
    .height(78.0)
    .open(Right)
    .left(170.0, 181.0)
    .height(106.0)
    .open(Left)
    .right(150.0, 186.0)
    .height(134.0)
    .gate()
    .left(70.0, 196.0)
    .height(156.0)
    .right(90.0, 191.0)
    .height(178.0)
    .halfway()
    .straight(230.0)
    .crest(196.0)
    .height(176.0)
    .gap_at(0.62, 70.0)
    .right(140.0, 196.0)
    .height(146.0)
    .left(90.0, 186.0)
    .height(122.0)
    .right(110.0, 186.0)
    .height(96.0)
    .gate()
    .left(120.0, 186.0)
    .height(74.0)
    .open(Left)
    .right(80.0, 191.0)
    .height(52.0)
    .left(60.0, 211.0)
    .height(30.0)
    .right(220.0, 211.0)
    .height(20.0)
    .straight(150.0)
}
