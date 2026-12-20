"""`uv run mini <command>`: design, generate, simulate."""

from __future__ import annotations

import argparse
import sys

from mini_sim import FIXTURES, codegen, fixtures
from mini_sim.design import design, report
from mini_sim.params import load


def cmd_design(_: argparse.Namespace) -> int:
    p = load()
    g = design(p)
    ixx, iyy, izz = p.inertia_kg_m2
    print(f"mass {p.mass_kg * 1000:.1f} g   inertia {ixx:.3e} {iyy:.3e} {izz:.3e} kg m^2   hover at {p.hover_fraction:.3f} of full thrust")
    print(f"rate  kp {g.rate_kp:.2f}  ki {g.rate_ki:.1f}  kd {g.rate_kd:.3f}   yaw kp {g.yaw_kp:.2f} ki {g.yaw_ki:.2f}"
          f"   angle kp {g.angle_kp:.2f}")
    need_pm, need_gm = p["control"]["phase_margin_min_deg"], p["control"]["gain_margin_min_db"]
    ok = True
    for name, m in report(p).items():
        good = m.phase_deg >= need_pm and m.gain_db >= need_gm
        ok &= good
        print(f"  {name:<28} crossover {m.crossover_rad_s:6.1f} rad/s  phase margin {m.phase_deg:5.1f} deg  "
              f"gain margin {m.gain_db:5.1f} dB  {'ok' if good else 'LOW'}")
    return 0 if ok else 1


def cmd_codegen(_: argparse.Namespace) -> int:
    codegen.main()
    return 0


def cmd_fixtures(_: argparse.Namespace) -> int:
    fixtures.main()
    return 0


def cmd_check(_: argparse.Namespace) -> int:
    """Fail if the generated files are not what params.toml gives now."""
    stale = []
    p = load()
    for path, text in ((codegen.OUT, codegen.render(p)), (codegen.OUT_TS, codegen.render_ts(p))):
        if not path.exists() or path.read_text() != text:
            stale.append(str(path))
    stale += [name for name, text in fixtures.render().items() if (FIXTURES / name).read_text() != text]
    for name in stale:
        print(f"stale: {name} (run `uv run mini codegen` and `uv run mini fixtures`)")
    return 1 if stale else 0


def cmd_report(args: argparse.Namespace) -> int:
    from mini_sim import plots, scenarios

    for name, run in scenarios.ALL.items():
        if args.only and name not in args.only:
            continue
        result = run()
        print(result.name)
        for key, value in result.numbers.items():
            print(f"    {key:<30} {value:.3f}" if isinstance(value, float) else f"    {key:<30} {value}")
        if args.plots:
            print(f"    plot: {plots.save(name, result)}")
    return 0


def main() -> None:
    ap = argparse.ArgumentParser(prog="mini")
    sub = ap.add_subparsers(dest="command", required=True)
    sub.add_parser("design", help="gains and stability margins from params.toml").set_defaults(fn=cmd_design)
    sub.add_parser("codegen", help="write firmware/mini-params/src/lib.rs and the phone app constants").set_defaults(fn=cmd_codegen)
    sub.add_parser("fixtures", help="write fixtures/*.json").set_defaults(fn=cmd_fixtures)
    sub.add_parser("check", help="fail if generated files are stale").set_defaults(fn=cmd_check)
    rep = sub.add_parser("report", help="fly every scenario against the firmware core")
    rep.add_argument("only", nargs="*")
    rep.add_argument("--plots", action="store_true", help="save a PNG per scenario in sim/out/")
    rep.set_defaults(fn=cmd_report)
    args = ap.parse_args()
    sys.exit(args.fn(args))


if __name__ == "__main__":
    main()
