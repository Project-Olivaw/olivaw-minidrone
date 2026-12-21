/** What this video is about: names, links, thumbnail words, the parts card, the YouTube text. */
import { Project } from "./kit/types";
import { hasPic, picOr } from "./manual";

/** The parts card shows only the parts whose picture the manual has already drawn. */
const PARTS: [pic: string, qty: string, name: string][] = [
  ["part-board", "1", "board (the frame)"],
  ["part-devkit", "1", "ESP32 DevKit"],
  ["part-imu", "1", "MPU-6500"],
  ["part-motor", "4", "8520 motor"],
  ["part-prop", "4", "propeller"],
  ["part-battery", "1", "1S LiPo, extra"],
];

export const PROJECT: Project = {
  slug: "olivaw-minidrone",
  name: "Olivaw Minidrone",
  titleLines: ["Olivaw", "Minidrone"],
  kicker: "Solder it, check it, fly it",
  author: "Juan Manuel Young Hoyos",
  handle: "@Youngermaster",
  org: "Project Olivaw",
  repo: "github.com/Project-Olivaw/olivaw-minidrone",
  links: [
    { what: "Manual, firmware, apps, and every source (docs/sources.md)", url: "github.com/Project-Olivaw/olivaw-minidrone" },
    { what: "The board's design: Cherglow E1 Mini", url: "oshwhub.com/songge8/project_qqqyfdkm" },
    { what: "Flix, the root of the stock firmware", url: "github.com/okalachev/flix" },
  ],
  hero: picOr("hero"),
  // The manual's map picture is wide and would cover the chapter titles: chapter cards stay plain.
  map: "",
  thumb: { lines: ["SOLDER", "YOUR OWN", "DRONE"], badge: "ESP32 kit" },
  parts: {
    items: PARTS.filter(([pic]) => hasPic(pic)),
    footer: "40 small parts, 5 connectors, 2 headers · battery sold separately · full list in the manual",
  },
  youtube: {
    titles: [
      "A drone that arrives as a bag of parts: soldering an ESP32 mini drone kit, with every check before power",
      "Olivaw Minidrone: soldering and building the XW_Z1 ESP32 mini drone kit",
      "ESP32 mini drone kit build guide (XW_Z1 / E1 Mini, MPU-6500, AO3416, 8520 motors, own Rust firmware)",
    ],
    about:
      "A solder-it-yourself ESP32 mini drone kit, from the bag of parts to the first flight: what is in the box, the tools, the soldering order, " +
      "the multimeter checks before the battery goes in, where each motor and propeller goes, and the first flight on the stock firmware. " +
      "Then the same drone on the bench with our own Rust firmware, propellers off.",
    partsLine:
      "Parts: XW_Z1 V2.0 kit (board, 30-pin ESP32 DevKit, MPU-6500 module, four AO3416, four 8520 brushed motors, propellers), a 1S LiPo with a PH 2.0 plug (not in the kit), " +
      "soldering iron with a fine tip, lead-free solder (Sn99.3Cu0.7, tip about 350 C), flux, tweezers, multimeter.",
    tags: "drone, quadcopter, ESP32, drone kit, soldering, SMD soldering, 0603, MPU-6500, AO3416, 8520 motor, Flix, flight controller, Rust, embedded Rust, DIY drone",
  },
};
