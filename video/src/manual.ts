/**
 * What the assembly manual offers right now: its steps and the names of its pictures.
 * src/manual.json is written by prepare.sh (run by `pnpm sync`); it is empty until the manual is built.
 */
import manualJson from "./manual.json";

export type ManualStep = { id: string; title: string; tag: string; need: string[]; img: string };

const MANUAL = manualJson as { steps: ManualStep[]; pics: string[] };

export const hasPic = (name: string): boolean => MANUAL.pics.includes(name);
/** The picture name if the manual has it, else "" (cards and slots then show no picture). */
export const picOr = (name: string): string => (hasPic(name) ? name : "");
export const manualStep = (id: string): ManualStep | undefined => MANUAL.steps.find((s) => s.id === id);
