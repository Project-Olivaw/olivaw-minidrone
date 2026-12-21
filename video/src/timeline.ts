/**
 * The whole video as data. A `slot` is a piece of your footage: it shows a placeholder until
 * footage/<id>.mp4 exists. A `card` is drawn in code.
 *
 * The build chapters follow the assembly manual's step ids (docs/manual/steps.json). Each beat
 * below carries its own title, so the video is complete before the manual exists; when the manual
 * has the step, its title, parts and picture replace ours (src/manual.json, written by prepare.sh).
 *
 * Nothing is filmed yet: the kit is still loose parts. Every slot below is a placeholder.
 */
import { C } from "./kit/theme";
import { Seg, Step, card, slot, stepSegments } from "./kit/types";
import { hasPic, manualStep } from "./manual";

/** One build step in the video: the manual's step id, our title for it, what to film, what to say. */
type Beat = [id: string, title: string, film: string, say: string];

const BEATS: Beat[] = [
  ["A1", "Sort the parts and read the board", "Top view: every tape of parts laid out in rows with its value written on it, then a finger following the white print on the board", "Before the iron is hot: every part named, every pad found."],
  ["B1", "Resistors", "Close-up: one 0603 resistor. Tin one pad, slide the part in with tweezers, solder the other end. Then the row of them done", "Smallest parts first. One pad tinned, the part slid in, then the other end."],
  ["B2", "Small capacitors", "Close-up: the 100 nF capacitors going down the same way", ""],
  ["B3", "Diodes", "Close-up: the bar on the diode next to the bar printed on the board, then soldered", "Four diodes. The bar goes to battery plus. Backwards, it is a short circuit."],
  ["B4", "Transistors and regulator", "Close-up: a MOSFET held by one leg, straightened, then the other two legs. Then the regulator", "Four transistors, one per motor, and the regulator."],
  ["B6", "Big capacitors", "Close-up: the mark on the can against the mark on the board, then soldered from below", "Two big capacitors. The marked side is minus."],
  ["B7", "Connectors", "Top view: battery connector and four motor connectors, each held flat while one pin is soldered", "Connectors: one pin, check it sits flat, then the rest."],
  ["B8", "Sensor module", "Close-up: the MPU-6500 module flat on the board, pad names readable, every pad filled", "The sensor lies flat. If it is crooked, level is crooked."],
  ["B9", "Headers", "Headers plugged onto the DevKit first, dropped into the board, one pin per row, then all thirty. DevKit pulled off again", "The DevKit holds the headers straight while I solder them. Then it comes off again."],
  ["D1", "The battery's polarity", "Close-up: meter probes in the back of the battery plug, the display, then the plug held next to the socket", "These plugs are not standard. I measure which side is plus before it ever goes in."],
  ["D2", "Power without the DevKit", "Battery in, DevKit and motors still off: power light on, motor lights dark, meter on the 3.3 volt pad, a finger on the regulator", "First power, with nothing expensive on the board. Three point three volts, and nothing gets warm."],
  ["D3", "Plug the DevKit in", "Battery out. DevKit pushed in, USB connector on the battery connector's side, a look along both rows of pins", "The DevKit goes in, USB on the same side as the battery connector."],
  ["E1", "Motors into their mounts", "Top view: four motors into their rings, red and blue leads at two corners, black and white at the other two. No propellers in the frame", "Red and blue wires front left and rear right. Black and white on the other two."],
  ["E2", "Prove each motor", "A tape flag on each shaft, no propellers. One motor at a time: the right one turns, the right way", "No propellers. A flag of tape on each shaft, and one motor at a time."],
  ["F1", "Battery", "Battery into the bracket under the board, strapped, then the drone balanced on two fingertips", ""],
  ["F2", "Bumper", "Printed bumper pressed onto the four motors from above", "A printed bumper keeps the tips off the wall."],
  ["F3", "Propellers", "Close-up of the A and B marks, four propellers pressed on, each turned once by hand", "Propellers last. A on front left and rear right, B on the others."],
];

const CHAPTER: Record<string, [name: string, makes: string]> = {
  A: ["Before the iron", "sort, label, read the board"],
  B: ["Soldering", "flat parts first, tall parts last"],
  D: ["First power", "battery, then the DevKit"],
  E: ["Motors", "four corners, two directions"],
  F: ["Ready to fly", "battery, bumper, propellers last"],
};

/** The manual's step when it has one, else our own title and no picture. */
const steps: Step[] = BEATS.map(([id, title]) => {
  const m = manualStep(id);
  return { id, title: m?.title ?? title, tag: m?.tag ?? "", need: m?.need ?? [], img: m && hasPic(m.img) ? m.img : "", text: "" };
});

const builds = stepSegments(steps, {
  shots: Object.fromEntries(BEATS.map(([id, , film, say]) => [id, [film, say] as [string, string]])),
  chapters: CHAPTER,
  after: {
    B9: [
      card("meter", "Checks before power", "pairs", "Before any power", "", 14, "Board finished, nothing plugged in. Four measurements decide whether the battery goes in.", {
        pairs: {
          left: "Measure",
          right: "Good",
          rows: [
            ["Battery socket", "no beep", C.red],
            ["Diode bar to plus", "beep, all four", C.orange],
            ["Gate to ground", "about 10 k", C.blue],
            ["Pin to next pin", "no beep", C.green],
          ],
          note: "Multimeter only, nothing plugged in. Across the battery socket, from each diode's bar pad to battery plus, from each transistor gate to ground, between neighbouring pins.",
        },
      }),
      slot({ id: "meter-checks", chapter: "Checks before power", secs: 14, title: "Meter before battery",
        film: "Close-up: probes across the battery socket (silence), then on a diode pad and battery plus (beep), then a gate to ground with the display readable", say: "Silence here. A beep here. Ten thousand ohms here. Now it may see a battery." }),
    ],
    D2: [
      slot({ id: "flash-stock", chapter: "First power", secs: 14, title: "Stock firmware onto the DevKit",
        film: "Screen and the DevKit alone on USB, not on the drone: back up its flash, then write the stock image. Phone showing the drone's Wi-Fi network", say: "The DevKit gets its firmware before it meets the board. First a backup, then the stock image." }),
    ],
    E1: [
      card("layout", "Motors", "pairs", "Which motor goes where", "", 13, "Seen from above, nose away from you. Two turn each way, and neighbours never match.", {
        pairs: {
          left: "Corner",
          right: "Wires, prop",
          rows: [
            ["Front left", "red + blue, A", C.orange],
            ["Front right", "black + white, B", C.blue],
            ["Rear left", "black + white, B", C.blue],
            ["Rear right", "red + blue, A", C.orange],
          ],
          note: "A corners turn clockwise, B corners counter-clockwise (vendor's sheet and the Flix project). Checked with a tape flag before a propeller goes on.",
        },
      }),
      card("fig-spin", "Motors", "figure", "Which way each propeller turns", "", 0, "Two turn each way, so they cancel. To turn, the drone speeds up one pair and slows the other.", { figure: "spin" }),
    ],
    F3: [
      slot({ id: "stock-flight", chapter: "First flight", secs: 16, title: "Stock firmware first",
        film: "Wide: calibration on the phone, then the first hover from the web page, bumper on, low over a soft floor. Keep the wobble in", say: "First it flies with the firmware it came with. Now I know my soldering works." }),
      slot({ id: "fail", chapter: "First flight", secs: 12, title: "What went wrong",
        film: "Whatever really goes wrong first, uncut: a motor that stays still, a flip on take-off, a drift into the wall. Then the cause on the bench", say: "It did not work the first time. This is what it was." }),
    ],
  },
});

export const TIMELINE: Seg[] = [
  slot({ id: "hook", chapter: "Intro", secs: 12, film: "The finished drone lifting off a table, bumper on, flown from a phone. Then a cut to the bag of loose parts it started as", say: "This arrived as a bag of loose parts. Here is every joint, and every check before the battery goes in." }),
  card("title", "Intro", "title", "Olivaw Minidrone", "Solder it, check it, fly it", 5),
  slot({ id: "box", chapter: "In the box", secs: 12, title: "What is in the box", film: "Top view: the board, the DevKit, the sensor module, four motors, propellers, the tapes of small parts, connectors and headers, laid out and pointed at one by one", say: "One board that is also the frame, forty small parts, four motors. The battery is not in the box." }),
  card("parts", "In the box", "parts", "What you need", "", 9, "The kit, and one small battery with the right plug."),
  slot({ id: "tools", chapter: "Tools", secs: 11, title: "Tools", film: "Top view: the cordless iron with a fine tip, the lead-free 0.8 mm solder, flux, tweezers, solder wick, a magnifier, the multimeter. A hand touches each", say: "A fine tip, lead-free solder, flux, tweezers, and a multimeter. The meter matters most." }),
  card("fig-solder", "Tools", "figure", "A lead-free joint", "", 0, "Lead-free melts at 227 degrees. The tip goes to about 350, and the joint gets flux and a second or two before the solder flows.", { figure: "solder" }),
  card("how", "How a motor is driven", "how", "One pin, one transistor, one motor", "", 21, "Each motor hangs on one transistor, switched by one pin. Three small parts next to it decide whether it survives."),
  card("fig-power", "How a motor is driven", "figure", "From the cell to a motor", "", 0, "The cell feeds the motor directly; the transistor switches its other lead twenty thousand times a second, and the regulator keeps the DevKit at 3.3 volts.", { figure: "power-path" }),
  ...builds,
  slot({ id: "props-off", chapter: "Our firmware", secs: 8, title: "Propellers off", film: "Close-up: four propellers pulled off and put in a cup, away from the drone", say: "For everything that follows, the propellers are in this cup." }),
  card("pin-map", "Our firmware", "pairs", "Which pin drives which motor", "", 13, "Our own firmware, written in Rust. Before anything else it has to drive the motor I think it drives.", {
    pairs: {
      left: "Pin",
      right: "Motor",
      rows: [
        ["GPIO 15", "front right", C.blue],
        ["GPIO 13", "rear right", C.orange],
        ["GPIO 12", "rear left", C.blue],
        ["GPIO 14", "front left", C.orange],
      ],
      note: "Read from the vendor's schematic. Checked on the real board with a meter, then with one motor at a time.",
    },
  }),
  slot({ id: "bench", chapter: "Our firmware", secs: 16, title: "On the bench, props off", film: "Screen and drone in one shot, NO propellers: flash our firmware, tick the propellers-off box in the bench app, tilt the drone by hand and watch the numbers follow, then one motor at low power", say: "The app will not spin anything until I say the propellers are off. Tilt it: the numbers follow. Motor one: motor one turns." }),
  card("end", "Our firmware", "end", "Build your own", "", 10, "The manual, the schematics, the firmware and every source are on GitHub. Flying on our own firmware is the next video."),
];
