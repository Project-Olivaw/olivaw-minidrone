"""Manual content, part 3: checks without power, first power, motors, finishing, the tether rig."""

CATALOG = {}

BLOCKS = [
    ("h", "C  Check, with no power"),
    ("p", "No battery, no USB, **no DevKit**, no motors. Every line of this table is one measurement with the "
          "multimeter. Do not go on to build D until every line is right: each wrong line is a fault that is cheap to "
          "find now and expensive to find with a battery."),
    ("img", "10-find-the-pads", 0.86),
    ("table", ["Check", "Meter", "Probes", "Good", "If not"], [
        ["C1 battery rail", "beep", "the two pads of U2", "no beep. The ohm reading climbs for a few seconds (C10 charging), then stays far above 1 k",
         "a beep is a short: a reversed diode, a solder bridge on a motor connector or on Q1 .. Q4"],
        ["C2 3.3 V rail", "beep", "3V3 pad and GND pad", "no beep, far above 1 k", "bridge on U1, on C7, C8, C11 or on the sensor module"],
        ["C3 rails apart", "beep", "battery plus and 3V3 pad", "no beep", "bridge between legs of U1"],
        ["C4 pull-downs", "ohms", "D15 pad and GND; then D13, D12, D14", "about 10 k each (10 k + 47 ohm)",
         "about 47 ohm or a beep: R2 / R4 / R6 / R8 has the wrong value or is bridged. No reading: a joint is open"],
        ["C5 divider, top", "ohms", "VP pad and battery plus", "about 10 k, or a little less", "33 k: R10 and R11 are swapped"],
        ["C6 divider, bottom", "ohms", "VP pad and GND", "between 20 k and 33 k `[measure]`", "10 k: R10 and R11 are swapped"],
        ["C7 diodes", "diode", "red on the motor connector pad that is not battery plus, black on battery plus; all four connectors",
         "0.15 to 0.45 V", "no reading: the diode is reversed or open. Do not power the board"],
        ["C8 motor LEDs", "diode", "the same two pads, probes swapped", "no low reading; the LED of that channel may glow faintly",
         "a reading like C7: the diode is reversed"],
        ["C9 connector pins", "beep", "the two pins of each motor connector", "no beep", "solder bridge between the pins"],
        ["C10 sensor", "beep", "VCC pad of the module and 3V3; GND pad of the module and GND", "beep, both",
         "the module is turned round or a joint is open"]]),
    ("note", "The values in C1, C2 and C6 depend on parts we could not measure, so they are given as ranges. What "
             "matters there is: no beep, and nothing near zero. Write your readings down and send them: they replace the "
             "`[measure]` marks."),

    ("h", "D  First power"),
    ("step", "D1", "The battery's polarity", "before anything is plugged in", [(1, "battery")], "t-d1-battery",
     "PH 2.0 battery leads are not standard: two batteries with the same plug can have plus and minus swapped. Set the "
     "meter to DC volts, push the probes into the back of the battery plug and find which contact is plus. Then hold "
     "the plug next to U2 the way it will go in: plus must meet the pad of U2 that is battery plus. If it does not, "
     "do not plug it in: swap the two contacts in the plug housing, or change the battery. Nothing on this board "
     "protects it against a reversed battery.", 7.6),
    ("step", "D2", "Power without the DevKit", "battery only", [], "t-d2-power",
     "DevKit and motors still off the board. Plug the battery in (a bench supply at 4.0 V limited to 0.3 A is even "
     "better). **Good:** the power LED (LED1) lights, the four motor LEDs stay dark, and the meter reads **3.2 to 3.4 V** "
     "between the 3V3 pad and GND and the battery's own voltage across U2. Touch U1, the diodes and the two cans after "
     "ten seconds: nothing may be warm. Anything else: unplug at once and go back to build C.", 7.4),
    ("warn", "**Flash the DevKit now, alone on its USB cable, before it ever meets the board.** A DevKit with its factory "
             "test program, or with nothing on it, leaves the two front motor pins pulled up, and the designer's own "
             "FAQ says a board powered like that can spin motors. Back up what the DevKit came with, then write the "
             "firmware you will use first: [`docs/05-stock-firmware.md`](../../docs/05-stock-firmware.md) has both "
             "steps. Only then go on to D3."),
    ("step", "D3", "Plug the DevKit in", "flashed first, battery unplugged", [(1, "devkit")], "d3",
     "Unplug the battery. Push the flashed DevKit into the headers with its **USB connector on the same side as the battery "
     "connector** and the antenna towards the front. All 30 pins must be in, none beside the header, none shifted by "
     "one. Then connect USB only: the DevKit's own LED lights, and so does LED1 of the board (the DevKit feeds the "
     "3.3 V rail through its own regulator). The motor LEDs must stay dark.", 7.2),
    ("warn", "**USB alone does not power the motors,** and it is not meant to: the motors hang on the battery rail, which "
             "USB does not reach. With USB and battery both connected, two 3.3 V regulators feed the same rail; the vendor "
             "does this in normal use, we have not measured it `[measure]`. Plug the battery in only when a test needs it."),

    ("h", "E  Motors"),
    ("step", "E1", "Motors into their mounts", "4 times, NO propellers", [(4, "motor")], "e1",
     "Each motor sits in a rubber ring in its mount. The two motors with **red and blue** wires go **front left and "
     "rear right**; the two with **black and white** wires go **front right and rear left**. Push each motor in until "
     "all four stand at the same height, lead the wires along the arm to the nearest motor connector and plug them in "
     "with **battery and USB disconnected**. "
     "If your motors came without plugs, solder the plug leads to the motor wires and cover each joint with "
     "heat-shrink tube.", 7.4),
    ("warn", "**From now on a motor can turn whenever the board has power.** Propellers off, wires and fingers clear of "
             "the shafts, and expect the two front motors to twitch when the battery goes in or the DevKit resets."),
    ("img", "04-motor-layout", 0.62),
    ("img", "fig-spin", 0.62),
    ("p", "**Fig 3.** Seen from above, front right and rear left turn counter-clockwise and take the B propellers; front "
          "left and rear right turn clockwise and take the A propellers. Each pair pushes the body the other way round, "
          "so they cancel; to turn the nose left the firmware speeds up the clockwise pair and slows the other. The "
          "propeller colours here are a drawing: read the letter moulded on each real propeller."),
    ("step", "E2", "Prove each motor", "NO propellers, drone held down", [], "t-e2-flag",
     "Stick a small flag of tape on each shaft so you can see it turn, and hold the drone down or tape it to the bench. "
     "Run one motor at a time **at low power from our desktop bench app**: it spins nothing until you confirm the "
     "propellers are off ([`docs/07-bench-bring-up.md`](../../docs/07-bench-bring-up.md)). For each motor check "
     "three things: the **right** motor turns, its LED lights with it, and it turns the way the layout picture "
     "says, seen from above. The spin directions and wire colours of the picture come from the vendor's sheet; one "
     "independent firmware for this board states the opposite `[measure]`. This test is what decides.", 7.6),
    ("warn", "**The vendor firmware's console also has motor tests (`mfr`, `mfl`, `mrr`, `mrl`), and they are not gentle:** "
             "each one runs its motor at **full power for three seconds**, with nothing to stop you if a propeller is "
             "on. If you use them: propellers off, drone held down, glasses on, hands away."),
    ("table", ["If", "Then"], [
        ["a different motor turns", "the DevKit is shifted in its headers, or two motor plugs are swapped"],
        ["a motor turns by itself", "a dry joint on its 10 k pull-down, or a burnt transistor: battery out, check C4 for that channel"],
        ["the motor turns the wrong way", "first check that the wire colours match the corner; if they do, the two wires are "
                                          "swapped in the plug: lift the tiny latch of each contact, swap them, test again"],
        ["the LED lights but the motor does not turn", "the plug is not seated, or the motor is faulty: swap it with its diagonal twin"],
        ["nothing happens on one channel", "check C4 again for that channel, then the joints of its transistor"],
        ["the board resets when a motor starts", "the battery cannot deliver the current: see troubleshooting in the guide"],
        ["a transistor gets hot", "stop. A shorted motor lead, a stalled motor or a reversed diode: check C7 and C9 again"]]),
    ("note", "Which wire colour is plus is not stated in any source we opened `[measure]`. That is why the test decides, "
             "not the colour. Write down what you find for each corner: it settles an open point of "
             "[`docs/sources.md`](../../docs/sources.md)."),

    ("h", "F  Finish"),
    ("step", "F1", "Battery", "under the board", [(1, "battery")], "f2",
     "The battery sits under the centre of the board, in the bracket, its lead towards the tail where the connector is. "
     "Fix it so it cannot slide: a rubber band or a strip of hook-and-loop. The drone must balance level when you hold "
     "it between two fingers at the middle of the left and right sides.", 6.4),
    ("step", "F2", "Bumper", "`guard`, optional, red PETG", [(1, "guard")], "f3",
     "The printed bumper clips onto the four motor cans from above and stops a propeller tip from touching a wall or a "
     "finger from the side. It is not a cage: fingers still reach the blades from above and below. Print the fit test "
     "first and try its clip on one motor.", 7.0),
    ("step", "F3", "Propellers", "only when the guide says so", [(4, "prop")], "f1",
     "Propellers marked **A** go on **front left and rear right**; **B** on **front right and rear left**. Push each one "
     "straight onto its shaft. Look from the side: the higher edge of each blade must be the one that leads when the "
     "motor turns its way, so that the air goes **down**. Turn every propeller one full turn by hand: it must clear "
     "the DevKit, the wires and the bumper. The first time they spin, the drone is held down: all four must blow "
     "downwards.", 7.6),
    ("warn", "**The propellers stay off until the guide tells you to put them on.** Every firmware test, every motor "
             "test and every calibration is done without them. A 75 mm propeller on an 8520 motor cuts skin and can "
             "injure an eye."),

    ("h", "G  The tether rig (optional)"),
    ("p", "A printed stand that holds the drone by its middle so that it can roll about 35 degrees each way and do "
          "nothing else. Our own firmware runs here, with propellers, before it is ever allowed to fly free. Print "
          "settings and masses: [`hardware/cad/CAD_REPORT.md`](../../hardware/cad/CAD_REPORT.md)."),
    ("parts", [(1, "base"), (2, "upright"), (1, "cradle"), (1, "pad"), (2, "623"), (1, "strap")]),
    ("screws",),
    ("step", "G1", "Uprights", "2 times", [(2, "upright"), (4, "insert"), (2, "623")], "g1",
     "Set two M3 inserts into the foot of each upright from below with the soldering iron (about 230 degrees C for "
     "PETG, no force). Push a 623 bearing into the round seat at the top with your thumb: it must stop flush and its "
     "inner ring must still turn.", 6.4),
    ("step", "G2", "Cradle", "", [(1, "cradle"), (3, "insert"), (1, "pad"), (1, "M3x16")], "g2",
     "One insert into each end of the cradle, one into its underside. Stick the TPU pad on the seat. The M3 x 16 "
     "screw in the underside insert is the ballast: screwed in or out, it trims the cradle so the drone hangs level.", 5.6),
    ("step", "G3", "Base, uprights, cradle", "", [(1, "base"), (4, "M3x8"), (2, "M3x12")], "g3",
     "Screw one upright to the base from below. Hold the cradle between the uprights and pass an M3 x 12 through each "
     "bearing into the cradle's end insert, then screw the second upright down. The cradle must swing freely and come "
     "to rest level. Clamp the base to the bench.", 7.2),
    ("step", "G4", "Drone on the rig", "propellers still off", [(1, "strap")], "g4",
     "Seat the drone on the pad, nose along the axle or across it as the bench test asks, and pass the strap over the "
     "board and under the cradle. The strap must not press on a part, a wire or the DevKit, and no propeller disc may "
     "reach it. Tug the drone: it must not shift.", 7.6),

    ("h", "What comes next"),
    ("table", ["Step", "Where"], [
        ["Back up the DevKit, flash and fly the vendor's firmware once", "[`docs/05-stock-firmware.md`](../../docs/05-stock-firmware.md)"],
        ["Flash our Rust firmware", "[`docs/06-flash-our-firmware.md`](../../docs/06-flash-our-firmware.md)"],
        ["Bench bring-up with the desktop app, propellers off", "[`docs/07-bench-bring-up.md`](../../docs/07-bench-bring-up.md)"],
        ["Tethered tests on the rig", "[`docs/08-tether-rig.md`](../../docs/08-tether-rig.md)"],
        ["First flight, and what must be true before it", "[`docs/09-first-flight.md`](../../docs/09-first-flight.md)"],
        ["When something does not work", "[`docs/12-troubleshooting.md`](../../docs/12-troubleshooting.md)"],
        ["Safety, LiPo care", "[`docs/13-safety.md`](../../docs/13-safety.md)"]]),
]
