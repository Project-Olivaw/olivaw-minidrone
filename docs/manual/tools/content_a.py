"""Manual content, part 1: what this is, the kit, tools, how to solder. See build_docs.py for the block types."""

# key -> (label, picture or screw length)
CATALOG = {
    "M3x8": ("M3 x 8", 8), "M3x12": ("M3 x 12", 12), "M3x16": ("M3 x 16", 16), "insert": ("M3 insert", "insert"),
    "board": ("drone board", "part-board"), "devkit": ("ESP32 DevKit", "part-devkit"), "imu": ("MPU-6500 module", "part-imu"),
    "motor": ("8520 motor", "part-motor"), "prop": ("propeller", "part-prop"), "battery": ("1S battery", "part-battery"),
    "jig": ("soldering jig", "part-jig"), "guard": ("bumper", "part-guard"), "base": ("rig base", "part-rig_base"),
    "upright": ("rig upright", "part-rig_upright"), "cradle": ("rig cradle", "part-rig_cradle"), "pad": ("TPU pad", "part-rig_pad"),
    "623": ("623 bearing", "part-brg_623"), "strap": ("strap", "part-strap"),
}

BLOCKS = [
    ("h", "Read this first"),
    ("warn", "**Nothing in this manual was built or photographed.** The kit was reverse engineered from the vendor's "
             "schematic, parts list and firmware source; the real parts had not been soldered when this was written. "
             "**Every picture is a drawing** made by our CAD and schematic scripts: blocks stand for parts, and "
             "**where a part sits on the board in a drawing is a guess**. The white print on your board (the silkscreen) "
             "is the authority. Anything not confirmed on the real kit is marked `[measure]` here and in "
             "[`hardware/params.toml`](../../hardware/params.toml)."),
    ("p", "The kit is a small quadcopter whose circuit board is also its frame. It arrives as a bare board and bags of "
          "loose surface-mount parts: 40 of them, most 1.6 mm long. This manual takes you from those bags to a drone "
          "that passed its electrical checks, in seven builds. Do them in this order."),
    ("img", "map", 0.82),
    ("table", ["", "Build", "What you make"], [
        ["**A**", "Prepare", "sort the parts, cut the board panel, set the board in the jig"],
        ["**B**", "Solder", "lowest parts first: resistors, capacitors, diodes, transistors, regulator, LEDs, connectors, headers last"],
        ["**C**", "Check, no power", "eyes first, then the multimeter: no short circuit, every pull-down in place"],
        ["**D**", "First power", "without the DevKit, then with it"],
        ["**E**", "Motors", "into their mounts, plugged in, each one proven with no propeller"],
        ["**F**", "Finish", "battery, propellers, the printed bumper"],
        ["**G**", "Tether rig", "optional, printed: holds the drone so it can only roll, for testing our own firmware"]]),
    ("p", "In the 3D pictures the **coloured** parts are the ones you add in that step, **pale** parts are already there, "
          "and a blue arrow shows the way a part goes on."),
    ("warn", "**Five rules.** Propellers off for every test on the bench. Never run the motors from USB power: they run "
             "from the battery. Check the polarity of every battery before it is plugged in. Safety glasses when "
             "soldering, cutting and spinning motors. Never charge or leave a LiPo unattended, and never use one that "
             "is swollen or was punctured."),
    ("warn", "**Motors can turn before any firmware runs.** Two of the four motor pins of the ESP32 (GPIO 14 and 15, the "
             "front motors) pull themselves up after a reset, which puts about 0.6 V on a transistor gate that starts "
             "to conduct between 0.4 and 1.1 V. So: flash the DevKit **before** it is ever plugged into the board, never "
             "connect the battery while a DevKit with unknown firmware is plugged in, and expect a twitch of the front "
             "motors at every power-up and reset. One more reason the propellers stay off."),
    ("p", "**Where to look when this manual is not enough.** The kit is a relabelled Cherglow E1 Mini. Its designer "
          "publishes a manual and a fault-finding FAQ at [docs.cherglowtech.com](http://docs.cherglowtech.com/) and a "
          "22 minute build video on Bilibili, [BV12vsX6xEDa](https://www.bilibili.com/video/BV12vsX6xEDa/); neither "
          "needs an account. They show the designer's own board versions, not `XW_Z1 V2.0`: where they and your "
          "board's print disagree, the print wins."),
    ("p", "What happens after this manual (stock firmware, our firmware, bench tests, first flight) is in the numbered "
          "guide: [`docs/00-overview.md`](../../docs/00-overview.md). Where every fact came from: "
          "[`docs/reverse-engineering/`](../../docs/reverse-engineering/README.md) and "
          "[`docs/sources.md`](../../docs/sources.md)."),

    ("h", "What is in the box"),
    ("p", "Count your kit against this list before you start, and keep every part in its labelled tape until the moment "
          "it is soldered: most of these parts carry no readable marking, and a 47 ohm resistor looks exactly like a 10 k one."),
    ("parts", [(1, "board"), (1, "devkit"), (1, "imu"), (4, "motor"), (4, "prop")]),
    ("table", ["Designator", "Part", "Size", "Qty"], [
        ["R1, R3, R5, R7", "resistor 47 ohm", "0603", "4"],
        ["R2, R4, R6, R8, R11", "resistor 10 k", "0603", "5"],
        ["R9, R12, R13, R14, R15", "resistor 1 k", "0603", "5"],
        ["R10", "resistor 33 k", "0603", "1"],
        ["C1, C2, C3, C4, C6, C8, C9", "capacitor 100 nF", "0603", "7"],
        ["C5, C7", "capacitor 22 uF", "0805", "2"],
        ["C10, C11", "electrolytic capacitor 470 uF", "can, 6.3 mm", "2"],
        ["D1 .. D4", "Schottky diode 1N5819W", "SOD-123", "4"],
        ["Q1 .. Q4", "MOSFET AO3416", "SOT-23", "4"],
        ["U1", "regulator ME6118A33PG, 3.3 V", "SOT-89", "1"],
        ["LED1 .. LED5", "LED", "0805", "5"],
        ["U2", "battery connector, PH 2.0, 2 pins", "", "1"],
        ["U3 .. U6", "motor connector, MX 1.25, 2 pins", "", "4"],
        ["H1, H2", "female header, 15 pins", "2.54 mm", "2"],
        ["MPU1", "MPU-6500 sensor module", "10 pads", "1"]]),
    ("p", "Also in the box: four rubber rings (one per motor), motor plugs with leads, a storage box. 0603 means "
          "1.6 x 0.8 mm; 0805 means 2.0 x 1.25 mm. The full list with notes: [`hardware/bom.md`](../../hardware/bom.md)."),
    ("note", "**The battery is not in the box, and none of our orders has one yet.** Buy a **1S (3.7 V) LiPo** with a "
             "**PH 2.0 plug**, about 500 to 900 mAh (the seller names 900), rated **25C or more**, small enough for the bay "
             "under the board (about 40 x 25 x 9 mm `[measure]`), and a 1S charger. One cell is what the regulator and "
             "the motors are made for; a toy cell may power the board and still sag when four motors pull about 10 A, and "
             "a sagging battery resets the ESP32 in the air. **Never a 2S pack**: the 2S 1200 mAh packs on order are for "
             "other robots. A pack with another plug can take one of our PH 2.0 pigtails; check its polarity first."),
    ("note", "If your kit differs from this list (other values, an ESP32-S3 board as the listing says, 716 motors), stop "
             "and compare with [`docs/reverse-engineering/04-open-points.md`](../../docs/reverse-engineering/04-open-points.md): "
             "the board described here is `XW_Z1 V2.0` with a 30 pin ESP32 DevKit."),

    ("h", "Tools"),
    ("p", "Most of the bench is already here; the right-hand column says what still has to be bought."),
    ("table", ["Tool", "Why", "Ours"], [
        ["Soldering iron with temperature control, fine tip (1 to 2 mm)", "a big tip covers both pads of a 0603 at once",
         "Fanttik T1 Max"],
        ["Solder wire with flux core", "0.8 mm is thick for 0603: tin one pad, feed very little", "lead-free Sn99.3Cu0.7, 0.8 mm"],
        ["Flux pen or paste, no-clean", "the one thing that makes small parts easy", "**buy**"],
        ["Pointed tweezers", "to place and hold every part", "**buy**"],
        ["Desoldering braid, about 2 mm", "to take solder away: bridges, too much", "**buy**"],
        ["Multimeter with beep and diode mode", "every check in builds C and D", "AstroAI, 2000 counts"],
        ["Loupe, head magnifier or a phone in macro", "to look at each joint", "phone, or **buy**"],
        ["Small side cutters, a small file", "the board panel, the tabs", "**buy**"],
        ["Isopropyl alcohol, a brush", "to wash the flux off before the checks", "**buy**"],
        ["Safety glasses", "solder spits, cut tabs fly, motors spin", "**buy**"],
        ["Silicone mat, heat-shrink tube", "a heat-proof bench; covering new plug joints", "have both"],
        ["Wire stripper", "battery leads", "VCELINK, 14 to 24 AWG"],
        ["Logic analyser (optional)", "to see the motor PWM or the sensor's bus", "HiLetgo"],
        ["Tape or sticky putty", "to hold the board and the headers", "**buy**"],
        ["A USB cable that carries data", "charge-only cables look the same and do not work", "check"]]),
    ("p", "**Our wire is lead-free (Sn99.3Cu0.7).** It melts at **227 degrees C**; the listing's 217 is the figure for "
          "other lead-free alloys. Set the iron to **about 350**. Lead-free wets more slowly than leaded solder: put "
          "flux on every pair of 0603 pads before the part goes on, because the flux inside the wire burns off before a "
          "part this small is done, and give each joint its two or three seconds. A good lead-free joint is a little "
          "duller than a leaded one; judge it by its shape. If a joint takes more than three seconds, the tip is dirty "
          "or too small: clean it, add flux, do not press harder. Work with fresh air, wash your hands afterwards, keep "
          "food away from the bench."),

    ("h", "How to solder parts this small"),
    ("p", "Practise on the spare resistors first if the seller sent any. Every two-pad part (resistor, capacitor, diode, "
          "LED) goes on with the same four moves."),
    ("img", "06-two-pad-part", 1.0),
    ("p", "A dab of flux on the pads before each part is never wrong. Hold the part down with the tweezers while the "
          "first joint cools, or it lifts on one side. Then look at it."),
    ("img", "07-joints", 1.0),
    ("img", "fig-solder", 0.72),
    ("p", "**Fig 1.** The iron touches pad and end cap together; the solder only flows once the joint passes 227 C, and "
          "then it climbs the end cap in a concave ramp. Take the wire away first, then the iron, and keep still."),
    ("note", "**To take a part off again:** flux, then heat both ends in turn, quickly, until the part slides; or add "
             "solder so one blob covers both ends, and lift the part with the tweezers. Clean the pads with braid before "
             "the new part goes on. Pads this small come off the board if you pull on a part that is still soldered."),
]
