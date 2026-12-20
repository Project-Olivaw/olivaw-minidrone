# Sources

Every place information about this kit was found, what was taken from it, and how far it is
trusted. It exists for three readers: the owner, who may need to search further; anyone repeating
the build, who can see what was checked and against what; and anyone who doubts a claim in these
documents and wants to follow it back.

Everything here was opened on **2026-12-19**. Nothing was copied from a vendor document or from
vendor code into this repository: facts were read, then written in our own words and derived again
in `docs/derivations/`. Nothing that was downloaded was run.

## How to read the tables

**Trust**

| Level | Means | Examples |
| --- | --- | --- |
| Primary | The thing itself, or its maker's own document | The schematic, source code, a manufacturer's datasheet |
| Secondary | Somebody's copy, translation or summary of a primary source | A republication, a fork, a distributor page |
| Anecdotal | One person's experience | A forum thread, a build log, a video |
| Seller claim | Marketing text | A shop listing |

**Opened**

| Word | Means |
| --- | --- |
| read | The page was fetched and its text read |
| clone | The repository was cloned read-only and the named files read |
| pdf | The PDF was downloaded to a scratch folder and its text read |
| meta | A video's watch page was fetched (title, uploader, date, length). The video was not played |
| status | Only the HTTP status was checked, or the page answered but its content could not be read. Treat the row as an address, not as evidence |

## The groups

| File | Group | Sources |
| --- | --- | --- |
| [sources/01-kit.md](sources/01-kit.md) | The kit itself and its vendor pack (K) | 16 |
| [sources/02-flix.md](sources/02-flix.md) | The upstream project, Flix, and its lineage (F) | 10 |
| [sources/03-builds.md](sources/03-builds.md) | Other builds and forks of this kit (B) | 9 |
| [sources/04-videos.md](sources/04-videos.md) | Videos and build logs (V) | 15 |
| [sources/05-datasheets.md](sources/05-datasheets.md) | Datasheets (D) | 11 |
| [sources/06-tools.md](sources/06-tools.md) | Tools: flashing and drivers (T) | 12 |
| [sources/07-background.md](sources/07-background.md) | Background (G) | 4 |
| | Total | 77 |

The reading list of papers is separate: [papers/README.md](papers/README.md).

## What the search changed

Five findings that were not known when the work started.

1. **The kit is a relabelled Cherglow (琛光) E1 Mini.** Its designer publishes a full manual, a
   fault-finding FAQ, a command and parameter reference and current firmware on a plain web site
   that needs no account (K10, K13). The Baidu pack is not the only documentation.
2. **The build is on video without an account.** The designer's 22-minute build video is on
   Bilibili (V1), with a separate one on drift (V3).
3. **The firmware in the pack is an old snapshot.** It dates from mid-May 2026 (B3). Five days
   later the designer lowered the motor PWM from 78 kHz to 25 kHz "to reduce MOSFET stress" (K11),
   and later firmware uses a different network name and address (row 5 below).
4. **A second team has read the same board.** An independent firmware for "XW_Z1_V2.0" documents
   the same pins and divider as our reading of the schematic (B1).
5. **Powering the board with no firmware on the DevKit can turn motors.** The designer's FAQ says
   so (K10), and the datasheets explain it (row 9 below).

## Disagreements between sources

Each row: what the sources say, what we assume until the bench says otherwise, and the bench check
that settles it. None of these has been settled yet: the kit is still loose parts.

| # | Question | Who says what | Working assumption | How to settle it on the bench |
| --- | --- | --- | --- | --- |
| 1 | Classic ESP32 or ESP32-S3? | Listing: S3 (K1). Parts list, schematic symbol "ESP-WROOM-32" on "ESP32-DEVKITV1" (K2), the designer ("30-pin, no suffix, not C3, S3 or CAM", K9, K10) and B1: classic. S3 is real elsewhere in the family: the E1 Nano uses an S3 SuperMini (K15) and the firmware gained S3 support on 2026-04-28 (K11) | Classic ESP32 | Read the text on the module's metal shield (ESP-WROOM-32 or ESP32-WROOM-32). Count the pins: 2 x 15. Then `espflash board-info` (T5), which prints the chip type before anything is written |
| 2 | 716 or 8520 motors? | Listing: 716 (K1). Schematic part names "8520空心杯电机" (K2), the designer (K15), the sibling board (B6) and Flix (F1): 8520. 716 is the motor of Espressif's ESP-Drone (F10), a different airframe | 8520 | Calipers on the can: 8.5 x 20 mm against 7 x 16 mm. Shaft: 1.0 or 1.2 mm (K15), which decides which propellers fit |
| 3 | Motor pins | Classic ESP32: schematic (K2), vendor source (K4), current upstream (K11), B1 and B7 all agree: rear left 12, rear right 13, front right 15, front left 14. **Stock Flix differs**: front right 14, front left 15 (F1, F2). ESP32-C3 differs between the pack (4, 5, 8, 3) and current upstream (3, 10, 0, 1); S3 is 4, 5, 6, 7 in both (K4, K11) | The schematic's table. C3 and S3 tables are irrelevant to this board | Power off, continuity from each DevKit header pin to the 47 ohm gate resistor of each corner. Never flash a stock Flix image on this board: the front motors would be swapped |
| 4 | Receiver (SBUS) pin | Schematic: header H3 is on net D4 (K2). B1, current upstream (K11) and Flix (F1): 4. The vendor source in the pack: 16 (K4) | 4. The pack's firmware would not see a receiver wired to H3 | Continuity from the H3 signal pad to DevKit pins D4 and RX2. Only matters if a receiver is ever fitted |
| 5 | Network name and address of the stock firmware | Pack source and vendor sheet: `XW_Drone_WiFi`, `192.168.4.1:8080` (K3, K4). Current upstream: `Drone_WiFi`, `http://192.168.4.1`, and the designer's FAQ calls `:8080` the address of old firmware (K10, K11). The quick-start page spells it `Drone_WIFI` (K10). Stock Flix: `flix` (F3). A network named `ESP_XXXXXX` means the DevKit still has its factory test firmware (K10) | Whatever the DevKit arrives with is unknown. After flashing K5: `XW_Drone_WiFi` and port 8080 | Scan for networks before flashing anything and write down what appears; scan again after flashing. Password is `12345678` in every version |
| 6 | Motor PWM frequency | 78 kHz at 10 bits: the pack (K4), Flix on a classic ESP32 (F1), B2, B7. 38 kHz: Flix on C3 and S3 (F1), K8's port. 25 kHz: current upstream since 2026-05-20, reason given "MOSFET stress" (K11); its parameter page says "about 50000" for direct MOSFET drive in the same row that gives the default 25000 (K10). 20 kHz: B1 and our design. The 78 kHz figure is simply the fastest a 10-bit counter can run from 80 MHz (T10), not a tuned value | 20 kHz in our firmware. The stock image K5 will run 78 kHz | Oscilloscope on a gate and on a drain at 20, 25 and 78 kHz: rise and fall time against the period, ringing at turn-off. Without a scope: a finger on each MOSFET after 60 s at hover duty, propellers off, at each frequency; and listen, since below about 18 kHz the motors whine |
| 7 | Which motors turn clockwise? | Front left and rear right clockwise (A propellers, red and blue leads), front right and rear left counter-clockwise (B, black and white): the vendor sheet (K3), Flix (F2, F4) and B7. **B1 says the opposite** in one line ("RF and LR clockwise"). Flix warns that its own assembly photographs show an early build with inverted directions (F2) | The vendor and Flix table | Propellers off. A small tape flag on each shaft; run one motor at a time at low duty from the bench app and watch from above. Then with propellers on and the drone held down: all four must blow air downwards (K10) |
| 8 | Diode orientation | The schematic has each diode's cathode on VBAT (K2). The designer says the silkscreen bar is the reference because orientation differs between board versions (K10); B9 says V1.1 and V1.3 are opposite. Our board is none of those: it is "XW_Z1 V2.0" | Bar on the part to bar on the silkscreen | Before soldering: continuity from the silkscreen-bar pad of each diode footprint to the battery socket's positive pin. It must beep. After soldering, with the motor unplugged: diode test across each motor socket reads about 0.2 to 0.3 V one way and open the other. A reversed diode shorts the battery through the MOSFET the first time it switches (K10: a named cause of burnt MOSFETs) |
| 9 | Can motors turn before the firmware runs? | The designer's FAQ: yes, a board without firmware may spin motors, do not power it that way (K10). The datasheets agree: GPIO14 and GPIO15 (front left, front right) have their internal pull-up on after reset (D6); against the board's 10 k pull-down an internal pull-up of roughly 45 k (T2) puts about 0.6 V on the gate, inside the AO3416's 0.4 to 1.1 V threshold band (D2). GPIO12 and GPIO13 pull down. Nobody states how long it lasts | Treat the two front motors as live from power-on until our firmware has driven the pins low | Propellers off. Multimeter on the gate of the front-left and front-right MOSFETs while holding the DevKit in reset (EN button): expect a few hundred millivolts. Then watch the motors during a reset and during a flash. This is why the bench app has a propellers-off gate and why the manual flashes the DevKit before it meets the board |
| 10 | Battery rating | The designer: 25C or more (K10). Flix: able to give 15 A, so at least 15C for 1000 mAh, 25C recommended (F1, F4). Our `hardware/params.toml`: 15C minimum for 900 mAh. The JST PH plug itself is rated 2 A (D9) | Buy 25C | Measure sag: battery voltage at rest and at hover duty, propellers on, drone held down. If the 3.3 V rail dips (the regulator has 0.2 V of headroom at 3.5 V, D3) the ESP32 resets: that is the symptom of a weak cell |
| 11 | Flashing address | 0x0 for a merged image: vendor sheet "0x0000" (K3), designer "0x00" (K10), Flix "0" (F3), esptool (T1). The sibling board's page warns that a separate bootloader goes at 0x1000 on a classic ESP32 (B6). Both are true: they are different files | 0x0 for K5 and K13, which are merged 4 MiB images. Our own firmware is an ELF and `espflash flash` places it | Nothing to settle; listed because the two numbers appear side by side on the web. Save the factory contents first with `read-flash` (T1) |
| 12 | Propeller size | 65, 66 or 75 mm depending on shaft (K15); 75 mm on the sibling (B6); 65 or 55 mm on Flix (F1); 46 mm belongs to 716 motors (F10) | 75 mm, an estimate | Ruler, tip to tip. Check the A and B marks moulded near the hub |
| 13 | What licence covers what? | E1 Mini hardware: CC BY-NC-SA 4.0 (K9). CF-Drone and XW-Drone: GPL-3.0 with a no-selling clause (K4), since July 2026 with added brand-retention terms (K11). Flix, from which both derive: no licence file at all (F1, K7). The sibling board's page says GPL 3.0 (B6) | None of that code or artwork can be reused here safely | Not a bench question. It is the reason our firmware is written from our own derivations and our schematics are redrawn |

**Checks that came out consistent** (no disagreement, recorded so they are not repeated): the
designer gives a wheelbase of about 118 mm (K10) and the motor square measured on the cover is
84.4 mm, whose diagonal is 119.4 mm; the designer gives about 80 g with battery and the estimates
in `hardware/params.toml` add up to about 83 g with the guard; the battery divider is 10 k over
33 k in the schematic, in B1 and in `params.toml`; the IMU pins agree in K2, K4, K11, B1 and F1.

## Not reachable

So nobody spends time repeating the attempt. Dates are 2026-12-19.

| What | Where | What happened | What we know about it anyway |
| --- | --- | --- | --- |
| The vendor's download, `ESP32迷你无人机套件资料.rar` | Baidu Netdisk (link supplied with the kit) | Not attempted again: Baidu Netdisk needs its client and an account tied to a mainland China phone number | K7 republished its contents except three items, listed next |
| The vendor's tutorial video, `Tutorial Video_.mp4`, 685 MB | Inside the Baidu pack, folder "Reference Tutorial" | K7 leaves it out (over GitHub's file limit) | The vendor sheet says all soldering instruction is in it (K3). Closest public substitute: V1 |
| `CH341SER.EXE` and `flash_download_tool_3.9.5.exe` | Inside the Baidu pack | Deliberately not republished by K7 | Windows programs; replaced here by T5 and T7 |
| ZAVE E1 user manual | <https://manuals.plus/ae/1005012616490848> | HTTP 403 to both the fetch tool and `curl` | Search-result summaries only: same network name, password and `192.168.4.1:8080` as K3, a 3.7 V cell of about 900 mAh, and that the kit needs experience soldering small parts. Not opened, so not counted as a source |
| Our AliExpress listing, and the sibling listings 1005012616490848, 1005012862283604, 1005012932298929 and 3256813084250673 | es.aliexpress.com, www.aliexpress.com, nl.aliexpress.com, www.aliexpress.us | HTTP 200 but only the site shell without the listing; the others were seen in search results only | A search summary reports one buyer complaining that instructions and firmware needed a Chinese phone number to download. Unverified |
| Taobao kit listings | item.taobao.com, ids 1039398315259, 1075352339752, 1094647998801, 1098812979567, 1099763930032 | Shell page; content needs a login | Linked from K9, K10 and K11 as the designer's own kits |
| OSHWHub attachments (BOM sheet, firmware) and comments | K9, K16, B6 | The attachment tables and comment threads are empty for an anonymous reader | The firmware is reachable at K13 instead; the BOM is on the schematic |
| Cherglow QQ groups | Six group numbers listed in K10 | Need a QQ account | K10 says beta firmware appears there first |
| Two Bilibili videos | [BV19T816FE4W](https://www.bilibili.com/video/BV19T816FE4W/) (cited by K15 for the E1 Nano) and [BV18ho4BKEzt](https://www.bilibili.com/video/BV18ho4BKEzt/) (a search result carrying V1's title) | Both show Bilibili's "the video is gone" page | V4 and V1 are the live equivalents |
| A CSDN article on the LCSC mini drone ("从PCB设计到飞控调参") | <https://aihardware.csdn.net/69cbaee80a2f6a37c59bdc7d.html> | HTTP 404 | Search summary only. A second CSDN article that did open turned out to be a generic repost about ESP-Drone with errors and was discarded |
| MPU-6500 datasheet revision 1.3 and register map | invensense.tdk.com | HTTP 503 on the whole site | Revision 1.0 read from a mirror (D1). Retry before trusting register constants |
| WCH download pages | www.wch-ic.com | Answer 200; content drawn by script | Not needed on macOS (T7) |
| Molex PicoBlade page (for the 1.25 mm motor sockets) | www.molex.com | No answer within the time limit | The socket's part name is on the schematic (K2) |
| Cherglow parts-position map content | K12 | Loads, but the board is drawn by script | Open it in a browser while soldering, remembering it is for V1.3Y |
| Flix user videos on Google Drive and the Flix Telegram chat | Linked from F6 and F1 | Not opened: Drive previews and Telegram need a browser session | The YouTube videos V8 to V13 cover the same ground |

**Searches run** (so the gaps are visible): the board name, firmware name and network name in
English; "琛光 E1 Mini" with soldering and kit terms in Chinese; failure terms in Chinese (motor
not turning, burnt MOSFET, AO3416, 8520) restricted to Bilibili and CSDN; the ZAVE E1 name with
"soldering", "drift", "won't fly" in English; the kit in Spanish with "soldar", "montaje",
"tutorial"; Flix build logs on Hackaday, Reddit and Habr; and each datasheet by part number. The
failure-report searches and the Spanish search returned nothing about this kit: no forum thread
with a buyer's problems was found in any of the three languages.

## What we changed or improved, and why

Seeded with what is already decided. The main documents fill in the evidence column as the bench
work happens. Every row is **designed, not yet proven on the bench**.

| What the kit gives you | What this repository does instead | Why | Sources behind the decision | Status |
| --- | --- | --- | --- | --- |
| The vendor's XW-Drone firmware: Arduino, derived from Flix with the author's copyright lines removed, under a licence that forbids selling | Our own firmware in Rust, written from our own derivations (`docs/derivations/`), with no line of vendor or Flix code | The vendor code cannot be reused cleanly (row 13), and writing it from the physics is the point of the project. The stock image is still flashed once, first, to prove the hardware | K4, K7, K11, F1 | Designed, not yet proven on the bench |
| Motor tests typed into a console (`mfl`, `mfr`, ...) that run a motor at full speed, with a reminder in the text to take the propellers off | A bench app in which nothing spins until the operator confirms the propellers are off, and which runs one motor at low duty | A typed command with no interlock is how fingers get cut; the two front motors can also move before any firmware runs (row 9) | B2, K10, D2, D6 | Designed, not yet proven on the bench |
| A two-page sheet that points to a video nobody outside China can download | A soldering manual with a picture per step and multimeter checks before the battery is ever connected (shorts across the battery socket, diode direction, gate pull-downs) | The designer's own FAQ names the failures: dry 47 ohm and 10 k joints, reversed diodes, shorted motor leads. Each has a meter test that costs seconds | K3, K10, B9, G2 | Designed, not yet proven on the bench |
| Windows-only flashing: CH341 driver installer and Espressif's Flash Download Tool | macOS instructions: no driver on current macOS, find the port with `ls /dev/cu.*`, back up the factory flash, write with `espflash` | The owner works on a Mac; the vendor tool does not run there; installing WCH's driver on top of Apple's creates a second, broken port | T1, T3, T4, T5, T7 | Designed, not yet proven on the bench |
| 78 kHz motor PWM | 20 kHz, 11 bits available | 78 kHz is an artefact of the counter width, and the designer themself later lowered it to protect the MOSFETs (row 6) | K4, K11, T10, B1 | Designed, not yet proven on the bench |
