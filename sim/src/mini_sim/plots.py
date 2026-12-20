"""One picture per scenario: attitude (truth and estimate), motor duty, height."""

from __future__ import annotations

from pathlib import Path

import matplotlib

matplotlib.use("Agg")
import matplotlib.pyplot as plt
import numpy as np

from mini_sim import REPO_ROOT
from mini_sim.scenarios import Result

OUT = REPO_ROOT / "sim" / "out"


def save(name: str, result: Result, out_dir: Path = OUT) -> Path:
    log = result.log
    t, rpy, est = np.array(log.t), log.array("rpy_deg"), log.array("est_rpy_deg")
    duty, pos = log.array("duty"), log.array("pos")
    fig, axes = plt.subplots(3, 1, figsize=(9, 8), sharex=True)
    for col, (label, color) in enumerate((("roll", "tab:red"), ("pitch", "tab:blue"))):
        axes[0].plot(t, rpy[:, col], color=color, label=f"{label}, truth")
        axes[0].plot(t, est[:, col], color=color, linestyle=":", label=f"{label}, estimate")
    axes[0].set_ylabel("angle (deg)")
    axes[0].legend(loc="upper left", ncol=2, fontsize=8)
    for m in range(4):
        axes[1].plot(t, duty[:, m], label=f"M{m + 1}", linewidth=0.8)
    axes[1].set_ylabel("duty (thousandths)")
    axes[1].legend(loc="upper left", ncol=4, fontsize=8)
    axes[2].plot(t, pos[:, 2], color="black")
    axes[2].set_ylabel("height (m)")
    axes[2].set_xlabel("time (s)")
    for ax in axes:
        ax.grid(alpha=0.3)
    fig.suptitle(f"{result.name}: simulation, not a flight log")
    fig.tight_layout()
    out_dir.mkdir(exist_ok=True)
    path = out_dir / f"{name}.png"
    fig.savefig(path, dpi=110)
    plt.close(fig)
    return path
