"""Manual content, part 2: prepare the board and solder it."""

CATALOG = {}

GND = "the ground pad (pin 14 of either header row, picture in step B5)"

BLOCKS = [
    ("h", "A  Prepare"),
    ("img", "05-board-by-function", 1.0),
    ("step", "A1", "Sort the parts and read the board", "no soldering yet", [(1, "board")], "t-a1-tapes",
     "Lay the tapes out in the order of the table in **What is in the box** and write the value on each one. Then read "
     "your board: find every designator of this picture in the white print, and note which side each part is on. "
     "If a designator of the table is missing on the board, or the board has pads this manual never mentions, stop and "
     "write it down: your board is a different revision.", 7.0),
    ("p", "**The panel.** The design this kit descends from ships its board as one panel: the frame, four motor mounts "
          "and a battery bracket, joined by small tabs. If yours comes like that, cut the tabs with the side cutters "
          "(glasses on: the offcuts fly), file the stubs flat, and keep the small pieces for build E. How the mounts "
          "and the bracket attach to the frame was not seen on a real kit `[measure]`: the vendor's photographs are "
          "linked from [`docs/sources.md`](../../docs/sources.md), and the designer's build video shows the cut."),
    ("step", "A2", "Board into the jig", "`solder_jig`, optional", [(1, "jig"), (1, "board")], "a2",
     "The printed jig holds the board flat and still. Without a printer: tape the board to a piece of wood or stick it "
     "down with putty at two arms. The board must not move when you push a part with the tweezers.", 6.6),
    ("note", "If the board has parts on both sides, do the side with more parts first, and do the tall parts (C10, C11, "
             "connectors, headers) last whatever side they are on."),

    ("h", "B  Solder"),
    ("p", "Lowest parts first, so the iron always has room. One value at a time: open one tape, solder all its parts, "
          "close it, tick the line. Check each group with the loupe before the next."),
    ("p", "Fifteen of the forty parts are resistors, and twelve of them sit in the four motor channels. This is one channel; "
          "the table under it names the parts of all four."),
    ("img", "02-motor-channel", 0.86),
    ("step", "B1", "Resistors", "15 parts, 0603, either way round", [], "t-b1-resistor",
     "Resistors have no polarity. **R1, R3, R5, R7** are 47 ohm (gate resistors). **R2, R4, R6, R8** and **R11** are "
     "10 k (the four pull-downs that keep the motors off, and the top of the battery divider). **R9, R12, R13, R14, R15** "
     "are 1 k (LED resistors). **R10** is 33 k. A 47 ohm in a 10 k place leaves a motor without its pull-down: this is "
     "the group where a mix-up matters, so measure one resistor of each tape with the multimeter before you start. "
     "The designer's fault list starts here: a motor that does not turn is usually a dry joint on its 47 ohm "
     "resistor, a motor that turns by itself a dry joint on its 10 k.", 8.0),
    ("table", ["Value", "Where", "Done"], [
        ["47 ohm", "R1, R3, R5, R7", ""], ["10 k", "R2, R4, R6, R8, R11", ""],
        ["1 k", "R9, R12, R13, R14, R15", ""], ["33 k", "R10", ""]]),
    ("img", "01-power", 1.0),
    ("img", "fig-power-path", 0.86),
    ("p", "**Fig 2.** The same path drawn as parts, one motor channel on the bench: the cell into the battery socket "
          "U2, C10 across it, U1 making the 3.3 V the DevKit runs on, and the cell straight to the motor socket, with the "
          "MOSFET switching the motor's other lead at the duty the DevKit sets. The positions on this piece of board are "
          "a drawing; the silkscreen is the authority."),
    ("step", "B2", "Small capacitors", "9 parts, either way round", [], "t-b2-capacitor",
     "**C1, C2, C3, C4, C6, C8, C9** are 100 nF (0603). **C5** and **C7** are 22 uF (0805, visibly bigger). Ceramic "
     "capacitors have no polarity and no marking at all: never let two tapes be open at once. Do not solder C10 and C11 "
     "yet: they are tall.", 6.4),
    ("p", "From here on some parts have a right way round. Soldered backwards, a diode or an electrolytic capacitor "
          "can get hot or burst at first power, so each of them gets a check with the multimeter in build C."),
    ("img", "08-polarity", 1.0),
    ("img", "10-find-the-pads", 0.8),
    ("good", "**The print on the board is the authority, and the board itself can confirm it.** Put the multimeter on "
             "continuity (the beep), board not powered. Ground is the pad of the DevKit's GND pin: pin 14 of either "
             "header row. Battery plus is the pad of the battery connector U2 that does not beep to ground. If the "
             "names printed on your DevKit do not match this picture, trust the names."),
    ("step", "B3", "Diodes", "4 parts, SOD-123, POLARITY", [], "t-b3-diode",
     "**D1, D2, D3, D4.** The bar on the diode is its cathode. **Put the bar on the part over the bar printed on the "
     "board.** The designer warns that the direction of the diodes differs between board versions, so do not copy "
     "it from a photograph or a video of another board. Before soldering, confirm it: on the vendor's schematic "
     "the cathode is on battery plus, so the pad at the printed bar must beep to battery plus. If it does not, stop "
     "and write it down before you solder anything. A diode soldered backwards is a short circuit across the "
     "battery the moment its motor switches on, and it burns the transistor.", 7.8),
    ("img", "09-three-leads", 0.9),
    ("step", "B4", "Transistors and regulator", "Q1 .. Q4 (SOT-23), U1 (SOT-89)", [], "t-b4-bridge",
     "The four MOSFETs **Q1 .. Q4** switch the motors; **U1** makes 3.3 V. Each fits its pads only one way. Use little "
     "solder on the legs and look for bridges between them. The tab of U1 needs the iron for longer.", 6.0),
    ("step", "B5", "LEDs", "5 parts, 0805, POLARITY", [], "t-b5-led",
     "Find the cathode of each LED with the multimeter in diode mode: when the LED glows, the black "
     "probe is on its cathode. Many LEDs also carry a mark on the cathode side, but marks differ between makers, so "
     "trust the meter. The board print marks the cathode pad; if it is not clear, find it with the beep, as in the "
     "table below.", 6.8),
    ("table", ["LED", "Its two pads", "Which way"], [
        ["LED1 (power)", "one pad beeps to **ground**, or one beeps to **3V3**",
         "cathode on the ground side, anode on the 3V3 side"],
        ["LED2, LED3, LED4, LED5 (one per motor)", "one pad beeps to **battery plus**, or one beeps to a pad of that motor's connector",
         "anode on the battery plus side; cathode on the side of the motor connector pad that is NOT battery plus"]]),
    ("note", "Each LED sits in series with a 1 k resistor, so only one of its two pads beeps to anything. LED2 belongs "
             "to motor connector U3, LED3 to U4, LED4 to U5, LED5 to U6. A reversed LED harms nothing: it just stays dark. "
             "The design this kit descends from calls the LEDs and the two big capacitors optional; solder them anyway."),
    ("step", "B6", "Big capacitors", "C10, C11, POLARITY", [], "b6",
     "The two 470 uF cans. The black mark on top is **minus**; the cut corners of the plastic base are on the **plus** "
     "side. Minus goes to the pad that beeps to ground. Tin one pad, set the can, then heat the other tab from the "
     "side: the pads reach out from under the base. **A reversed electrolytic can burst.** Check twice.", 6.6),
    ("step", "B7", "Connectors", "U2 and U3 .. U6", [], "b7",
     "The battery connector **U2** (2 pins, 2.0 mm pitch, the bigger one) and the four motor connectors **U3 .. U6** "
     "(2 pins, 1.25 mm pitch). Each has an open side where the plug enters: the outline in the board print shows which "
     "way it faces. Solder the mounting tabs as well as the pins: they take the pull when you unplug.", 6.8),
    ("warn", "**The motor connector pins are 1.25 mm apart.** Use very little solder, then check with the beep that the "
             "two pins of each connector are NOT joined. A bridge here is a short across the transistor or the battery."),
    ("step", "B8", "Sensor module", "MPU1, 10 pads", [(1, "imu")], "b8",
     "The MPU-6500 module lies flat on the board, its pad names (VCC, GND, SCL, SDA, EDA, ECL, ADO, INT, NCS, FSYNC) "
     "over the same names in the board print: VCC is pin 1. If the kit brings a pin strip for it, push the strip through "
     "module and board and solder both sides; if not, hold the module flat and fill each hole with solder until it wets "
     "the pad below. Six pads carry signals (VCC, GND, SCL, SDA, ADO, NCS); solder all ten, the rest hold it down. "
     "It must sit **flat and square**: this is the part that tells the drone which way is up.", 6.6),
    ("step", "B9", "Headers", "H1, H2, last", [(1, "devkit")], "b9",
     "Plug both 15 pin headers onto the pins of the DevKit first: the DevKit keeps them straight and the right distance "
     "apart. Drop the pair into the board, tape it, turn the board over and solder **one** pin of each row. Check that "
     "both headers sit flat on the board, reheat and push if not, then solder the other 28 pins. Pull the DevKit off "
     "again: the checks of build C are done without it.", 7.0),
    ("good", "**Soldering done.** Wash the flux off with isopropyl alcohol and a brush, let it dry, and look at every "
             "joint with the loupe: shiny, concave, no solder between neighbours, no part standing on one end."),
]
