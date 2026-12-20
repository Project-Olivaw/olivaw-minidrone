/**
 * The explainer, drawn in code. 21 s in three parts:
 *   0 to 7    one pin switches one transistor, and the transistor switches one motor
 *   7 to 14   the three small parts beside it, and what each one is for
 *   14 to 21  the order to solder in, and the meter before the battery
 * It is an illustration of the circuit in the vendor's schematic, redrawn; values are the kit's.
 */
import React from "react";
import { AbsoluteFill } from "remotion";

import { easeOut, presence, rise, seg, useT } from "../kit/motion";
import { C, FONT, H, SAFE, W } from "../kit/theme";

const Headline: React.FC<{ t: number; from: number; to: number; top: string; bottom: string; accent: string }> = ({ t, from, to, top, bottom, accent }) => (
  <div style={{ position: "absolute", left: SAFE.x, top: 250, width: 800, fontFamily: FONT, color: C.ink }}>
    <div style={{ fontSize: 84, fontWeight: 900, lineHeight: 1.04, ...rise(t, from, to) }}>{top}</div>
    <div style={{ fontSize: 84, fontWeight: 900, lineHeight: 1.04, color: accent, ...rise(t, from + 0.35, to) }}>{bottom}</div>
  </div>
);

/** Duty of the drawn signal, 0..1: it breathes so the motor visibly speeds up and slows down. */
const duty = (t: number): number => 0.5 + 0.3 * Math.sin(1.1 * t);
/** Propeller angle in degrees: the integral of a speed proportional to the duty. */
const propAngle = (t: number): number => 900 * (0.5 * t - (0.3 / 1.1) * Math.cos(1.1 * t));

const WIRE = { stroke: C.ink, strokeWidth: 7, strokeLinecap: "round", fill: "none" } as const;

const Resistor: React.FC<{ x: number; y: number; vertical?: boolean; color: string; lit: boolean }> = ({ x, y, vertical = false, color, lit }) => (
  <rect x={vertical ? x - 22 : x - 60} y={vertical ? y - 60 : y - 22} width={vertical ? 44 : 120} height={vertical ? 120 : 44} rx={8} fill={lit ? color : C.paper} stroke={lit ? color : C.ink} strokeWidth={7} />
);

const Label: React.FC<{ x: number; y: number; text: string; color?: string; anchor?: "start" | "middle" | "end"; size?: number }> = ({ x, y, text, color = C.ink, anchor = "middle", size = 38 }) => (
  <text x={x} y={y} textAnchor={anchor} fontFamily={FONT} fontSize={size} fontWeight={700} fill={color}>{text}</text>
);

/** The motor stage of one corner. `lit` names the part being explained: "gate", "pull", "diode" or "". */
const Schematic: React.FC<{ t: number; lit: string }> = ({ t, lit }) => {
  const d = duty(t);
  const on = (t * 3) % 1 < d; // the drawn signal is slowed down enormously so it can be seen
  const hot = on ? C.orange : C.ink;
  const wave = Array.from({ length: 4 }, (_, k) => {
    const x0 = 1000 + k * 60;
    return `M ${x0} 800 L ${x0} 750 L ${x0 + 60 * d} 750 L ${x0 + 60 * d} 800 L ${x0 + 60} 800`;
  }).join(" ");
  return (
    <svg width={W} height={H} style={{ position: "absolute" }}>
      {/* battery plus rail, motor, drain */}
      <path d="M 1120 210 L 1780 210" {...WIRE} stroke={C.red} />
      <Label x={1110} y={222} text="battery +" color={C.red} anchor="end" />
      <path d="M 1520 210 L 1520 300 M 1520 440 L 1520 600" {...WIRE} stroke={hot} />
      <circle cx={1520} cy={370} r={70} fill={C.paper} stroke={hot} strokeWidth={7} />
      <g transform={`translate(1520 370) rotate(${propAngle(t)})`}>
        <ellipse cx={0} cy={0} rx={150} ry={13} fill={C.slate} opacity={0.85} />
        <circle cx={0} cy={0} r={13} fill={C.ink} />
      </g>
      {/* diode beside the motor: anode at the transistor, bar (cathode) at battery plus */}
      <path d="M 1520 520 L 1700 520 L 1700 400 M 1700 330 L 1700 210" {...WIRE} stroke={lit === "diode" ? C.red : C.ink} />
      <path d="M 1660 400 L 1740 400 L 1700 340 Z" fill={lit === "diode" ? C.red : C.paper} stroke={lit === "diode" ? C.red : C.ink} strokeWidth={7} strokeLinejoin="round" />
      <path d="M 1655 334 L 1745 334" {...WIRE} stroke={lit === "diode" ? C.red : C.ink} strokeWidth={11} />
      <Label x={1760} y={382} text="diode" anchor="start" color={lit === "diode" ? C.red : C.muted} />
      {/* transistor */}
      <path d="M 1520 600 L 1520 740 L 1520 860" {...WIRE} stroke={hot} />
      <path d="M 1486 620 L 1486 720" {...WIRE} strokeWidth={11} stroke={on ? C.orange : C.ink} />
      <rect x={1500} y={612} width={40} height={116} rx={8} fill={on ? C.orange : C.paper} stroke={hot} strokeWidth={7} />
      <Label x={1560} y={682} text="transistor" anchor="start" color={C.muted} />
      <path d="M 1470 860 L 1570 860 M 1490 880 L 1550 880 M 1508 900 L 1532 900" {...WIRE} />
      {/* gate: pin, 47 ohm, 10 k to ground */}
      <path d="M 1150 670 L 1240 670 M 1360 670 L 1486 670" {...WIRE} stroke={on ? C.orange : C.ink} />
      <Resistor x={1300} y={670} color={C.blue} lit={lit === "gate"} />
      <Label x={1300} y={626} text="47 ohm" color={lit === "gate" ? C.blue : C.muted} />
      <path d="M 1420 670 L 1420 705 M 1420 825 L 1420 860 L 1470 860" {...WIRE} />
      <Resistor x={1420} y={765} vertical color={C.green} lit={lit === "pull"} />
      <Label x={1386} y={778} text="10 k" anchor="end" color={lit === "pull" ? C.green : C.muted} />
      <rect x={970} y={630} width={180} height={80} rx={16} fill={C.blue} />
      <Label x={1060} y={684} text="ESP32 pin" color={C.paper} size={34} />
      <path d={wave} {...WIRE} stroke={C.blue} strokeWidth={6} />
      <Label x={1120} y={852} text={`on ${Math.round(d * 100)} % of the time`} color={C.blue} size={34} />
    </svg>
  );
};

const PARTS: [key: string, name: string, what: string, color: string][] = [
  ["gate", "47 ohm", "tames the rush into the gate", C.blue],
  ["pull", "10 k", "holds the motor off while the chip wakes up", C.green],
  ["diode", "Diode", "catches the kick when the motor switches off", C.red],
];

const ORDER: [name: string, height: number][] = [
  ["resistors", 70],
  ["capacitors", 100],
  ["diodes", 140],
  ["transistors", 180],
  ["connectors", 300],
  ["sensor, headers", 400],
];

export const MotorChannel: React.FC = () => {
  const t = useT();
  const drawing = presence(t, 0, 14.2);
  const lit = t < 7.6 ? "" : PARTS[Math.min(PARTS.length - 1, Math.floor((t - 7.6) / 2.1))][0];
  const c = presence(t, 14.2, 21.5);
  return (
    <AbsoluteFill style={{ background: C.mist }}>
      <div style={{ position: "absolute", inset: 0, opacity: drawing }}>
        <Schematic t={t} lit={lit} />
      </div>
      {/* 1: one pin, one transistor, one motor */}
      <Headline t={t} from={0.3} to={7.2} top="A pin switches" bottom="a motor on and off" accent={C.orange} />
      <div style={{ position: "absolute", left: SAFE.x, top: 480, width: 760, fontFamily: FONT, fontSize: 42, fontWeight: 600, color: C.muted, lineHeight: 1.25, ...rise(t, 1.4, 7.2) }}>
        Thousands of times a second. Longer on, faster motor.
      </div>
      {/* 2: the three small parts */}
      <Headline t={t} from={7.4} to={14.2} top="Three small parts" bottom="keep it alive" accent={C.blue} />
      <div style={{ position: "absolute", left: SAFE.x, top: 480, width: 800, fontFamily: FONT }}>
        {PARTS.map(([key, name, what, color], i) => (
          <div key={key} style={{ display: "flex", alignItems: "center", gap: 24, marginBottom: 18, ...rise(t, 7.7 + i * 2.1, 14.2) }}>
            <div style={{ width: 190, textAlign: "center", fontSize: 40, fontWeight: 900, color: C.paper, background: color, borderRadius: 14, padding: "8px 0" }}>{name}</div>
            <div style={{ fontSize: 38, fontWeight: 600, color: C.ink, lineHeight: 1.15, flex: 1 }}>{what}</div>
          </div>
        ))}
      </div>
      {/* 3: the order, and the meter */}
      <Headline t={t} from={14.4} to={21.5} top="Flat parts first" bottom="meter before battery" accent={C.red} />
      <div style={{ position: "absolute", right: SAFE.x, bottom: 250, width: 860, height: 520, display: "flex", alignItems: "flex-end", gap: 16, opacity: c, fontFamily: FONT }}>
        {ORDER.map(([name, h], i) => {
          const p = easeOut(seg(t, 14.8 + i * 0.45, 15.4 + i * 0.45));
          return (
            <div key={name} style={{ flex: 1, display: "flex", flexDirection: "column", alignItems: "center", opacity: p }}>
              <div style={{ fontSize: 44, fontWeight: 900, color: C.blue }}>{i + 1}</div>
              <div style={{ width: "100%", height: h * p, background: C.blue, borderRadius: "12px 12px 0 0" }} />
            </div>
          );
        })}
      </div>
      <div style={{ position: "absolute", right: SAFE.x, bottom: 150, width: 860, display: "flex", gap: 16, opacity: c, fontFamily: FONT }}>
        {ORDER.map(([name]) => (
          <div key={name} style={{ flex: 1, textAlign: "center", fontSize: 26, fontWeight: 700, color: C.ink, lineHeight: 1.1 }}>{name}</div>
        ))}
      </div>
      <div style={{ position: "absolute", left: SAFE.x, top: 480, width: 760, fontFamily: FONT, fontSize: 42, fontWeight: 600, color: C.muted, lineHeight: 1.25, ...rise(t, 17.6, 21.5) }}>
        Then the multimeter. A beep across the battery socket means stop.
      </div>
    </AbsoluteFill>
  );
};
