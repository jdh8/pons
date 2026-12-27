# The unattended week, 2027-01-01 to 2027-01-08

jdh8 is away 2027-01-01..08. Nobody can decide, sign (the YubiKey travels), or
push that week. This document is the plan for what `zoo` (16 cores, one pueue
slot shared with other projects) runs, why, how to launch it, and what is owed
on return. The launch is automatic (`at` job 2, 2026-12-31 20:00 local, 12:00
UTC). A session on 2026-12-29/30 still follows it for checklist steps 1 to 4
and the early preflight, with no other context, so it is self-contained and
exact.

## Principle

Queue only measurements whose every arm is already authored. No chained flips
(each needs jdh8's call), nothing that needs a signature or a push, and
nothing net-related (the freeze, `docs/ml-opt-out.md` §3). Every run is
independent of the others: each is frozen from `main` as it stands at queue
time by `scripts/queue-ab.sh`, and none stacks on another's result.

## The queue

| order | pueue label | runner | boards per arm per cell | cells | expected hours | what it answers |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | `ben-flip-gate-preflight` | `scripts/ab-ben-flip-gate.sh` | 64 | none | minutes plus the build | does the BEN fleet start unattended and does the pair score; unchecked on the 31st (jdh8 checks the early preflight, pueue 63) |
| 2 | `smoke-away-knobs` | `scripts/smoke-identity.sh` | 400,000 (seed 1) | both arms | under an hour | the two new knobs and their refactor leave `american()` and `american_instinct()` byte-identical |
| 3 | `overcall-raise-to-five` | `scripts/ab-overcall-raise-to-five.sh` | 1,638,400 | none ns ew both | about 5 | the five-level raise of partner's overcall over RHO's four-level bid |
| 4 | `opener-reopening-double-two` | `scripts/ab-opener-reopening-double-two.sh` | 1,638,400 | four cells | about 5 | opener's reopening double of a two-level overcall on shortness |
| 5 | `flip-gate` | `scripts/ab-flip-gate.sh` | 1,638,400 | four cells | about 3.5 | the flip gate of `docs/ml-opt-out.md` §6 as a dress rehearsal vs BBA |
| 6 | `play-stage1` | `scripts/ab-play-stage1.sh` | 256 boards a pairing (10 pairings) | none | ~24 (6 without BEN: 2 to 3 h; 4 with BEN: ~5 h each through one server at ~75 s/board) | Stage 1 of the card-play tournament (`docs/play-engine-plan.md`, phase 1): round robin of pons Monte-Carlo, bridge-rulebot, bgadll-cpp, EPBot and BEN. The six pairings without BEN were queued early on 2026-12-28 (`play-stage1-early`), so on the 31st this task resumes in `~/ab/pons-play-stage1` and plays only the four with BEN (about 21 hours). |
| 7 | `ben-flip-gate` | `scripts/ab-ben-flip-gate.sh` | 204,800 | four cells | about 66 | the same pair vs BEN Tier F: the first reading of the ladder arm against BEN |

Total about 104 hours of a 190-hour week; the rest is slack for the other
projects on the queue (poker, tsap-oo) and for a restart. Timing basis:
`opener-reopening-double` ran three arms in four cells at 1,638,400 boards in
4.7 hours (2026-12-25); `ben-law-raise` ran a 102,400-board Tier-F arm in 3.6
to 4.7 hours against 16 servers (2026-11-14).

## Why these

The BEN pair. `docs/ml-opt-out.md` §9 decision 1 (jdh8, 2026-12-07): the flip
gate takes one paired Tier-F measurement, recorded beside the BBA verdict,
not a veto. `docs/ben-gap-campaign.md` has only ever run the shipping arm
against BEN, so the net floor's worth against the north star is unknown. BEN
is slow, which makes it the one job that wants a week. It also yields a BEN
worklist (per-board jsonl by first divergent call).

The dress rehearsal. The anchor reads the net floor's paired worth at 204,800
boards in cells none and both, without the flip ledger's two knobs
(`three_level_fit = Some(10)`, `three_level_fit_not_vulnerable = Some(9)`):
+0.142 plain / +0.144 PD at `4b21316e` (2026-12-26). The gate asks four cells
on a fresh seed with the ledger on, non-inferior at δ = 0.002. This run is
expected to fail the gate. It prices an early flip per cell, which is jdh8's
call as a recorded trade-off. Context: the ledger of §10 moved the worth from
+0.389 (2026-11-29) to +0.142 in four weeks, but the last six anchors moved
it about 0.002 each.

The two knobs are the last two authorable items left on the nineteenth
worklist; details are in
[overcall-raise-fit.md](ml-opt-out/overcall-raise-fit.md) and
[ladder-doubles.md](ml-opt-out/ladder-doubles.md).

## Not queued, and why

- The play-engine tournament (correction, 2026-12-27): the phase 1 shims
  (`docs/play-engine-plan.md`) were built and reviewed that day (commit
  `a5ad7c68`), and all ten pairings passed a two-board dry run of the runner,
  so stage 1 is queued as order 6. Stage 2, the corpus check and the
  calibration readout remain unqueued because they depend on stage 1's read.
- A BEN Tier-S anchor of the ladder arm: needs the fleet restarted at tier s
  and the re-anchor script adapted; not built, offered for jdh8's nod.
- The older "owed measurement" backlog. Correction to what the agent told
  jdh8 on 2026-12-26: none of it is ready to queue. The three Zar and slam
  A/Bs (`docs/zar.md`) have no code; N2c, N2d, and the Lebensohl tails are
  unauthored; the `longer_major_response` re-measure was closed by 2026-10-16
  (`docs/archive/research-method-review-closed.md`); Strawberry round 18
  closed on 2026-12-16.
- Three lanes traced on 2026-12-26 and left unauthored
  (`docs/ml-opt-out/worklists.md`): the pass-out seat's double where the
  ladder overcalls a five-card minor at the two level over `(1M) - -` (312
  boards, +193 / +374), the same seat's `1NT` (187 boards, +193 / +238), and
  the ladder's four-level bid of our raised suit in the pass-out seat (204
  boards, +604 / +973, spread over many auctions). Each can join the queue if
  authored before the launch.
- The twentieth anchor (pueue 51) and pueue 53 to 56 (2026-12-26): all read by
  2026-12-27; what they surfaced was authored and queued separately (pueue 60
  to 62 and 64; 60 and 61 read by 2026-12-27, 62 and 64 in flight on
  2026-12-28, to be harvested in checklist step 1). No lane from them joined
  the away queue.

## Launch checklist (2026-12-30 or 31)

1. Harvest everything finished on pueue (the `/pueue` skill) and commit the
   reads.
2. Sign and push `main` (`/sign`); the key leaves with jdh8.
3. Commit or drop any uncommitted hunks: `scripts/queue-ab.sh` freezes dirty
   files into every worktree.
4. Add a `q` line to `scripts/away-queue-2027-01.sh` for any lane authored
   since 2026-12-26, above the flip gate.
5. Automatic: `at` job 2 runs `scripts/away-queue-2027-01.sh` at 2026-12-31
   20:00 local (12:00 UTC). Do not also run it by hand (fails on existing
   worktrees); `scripts/away-queue-2027-01.sh -n` still previews.
6. When the early preflight (pueue 63, `ben-flip-gate-preflight-early`,
   behind pueue 59 to 62, BOARDS=64, VULS=none) has run: its log
   `ab-results/ben-flip-gate-preflight-early.log` ends
   `idle-run: ... exited 0`, `diff.ladder.vs.net.none.plain.txt` exists in
   `ab-results/ben-flip-gate-preflight-early/`, and
   `scripts/ben-servers.sh status` prints nothing (the runner stopped the
   fleet it started). If it failed, fix the runner before the 31st or drop
   the `ben-flip-gate` line from the launcher; BBA runs do not depend on it.
   Read 2026-12-28: pueue 63 failed after 81 seconds. The fleet started and
   stopped and the `net` arm wrote its 16 shards, but `ben-gen` rejected
   `--our-floor american-instinct` (it took only `american` and
   `american-file`), so the `ladder` arm never ran. Fixed the same day
   (`ben-gen` now seats the ladder) and rerun as
   `ben-flip-gate-preflight-2`, same size, same three checks: all three
   held (exit 0 in 23 seconds after the build, the diff written, the fleet
   stopped). The `ben-flip-gate` line stays in the launcher.
7. Write the pueue task ids and each results dir into the agent's memory,
   then end the session. No watcher.

## Scheduled launch and reboots (added 2026-12-27)

On 2026-12-27 jdh8 requested an unattended launch at 2026-12-31 20:00 local
time. It is scheduled as `at` job 2 (`atq` lists it, `atrm 2` cancels it): a
login shell runs `scripts/away-queue-2027-01.sh` from `/home/jdh8/src/pons`,
logging to `ab-results/away-queue-launch.log`.

The job replaces only step 5 of the launch checklist. Steps 1 to 4 (harvest,
sign and push, a clean tree, any new `q` line) are still owed before 20:00 on
2026-12-31: the launcher freezes the checkout as it stands at that minute,
dirty files included. Step 6 runs early as pueue 63
(`ben-flip-gate-preflight-early`, worktree
`~/ab/pons-ben-flip-gate-preflight-early`, queued 2026-12-27) so jdh8 can
check it before leaving; its own label and worktree avoid colliding with the
launcher's `ben-flip-gate-preflight` on the 31st, which nobody checks (if it
fails, BBA runs go on and `ben-flip-gate` fails fast).

- **Reboot before launch.** `atd` is an enabled system service with its spool
  on disk, so the job survives. A job whose scheduled time passed while the
  box was down runs when `atd` starts.
- **Reboot after launch.** pueue keeps its state on disk and `pueued` is an
  enabled user unit with lingering on, so the queue comes back. However, pueue
  4.0.5 marks the task that was running `Killed` and, when any task is still
  queued, pauses the group ("to prevent unwanted execution", `restore_state`
  in its source), so the queue then waits for a human.
- **Automatic resume (installed 2026-12-27).** `scripts/pueue-resume.sh`
  undoes that: it restarts in place each task under `~/ab/` that `pueued`
  killed in the last 15 minutes (the runners are resumable per cell or per
  pairing) and starts the groups. `scripts/pueue-resume.sh --install` writes
  and enables a user unit that runs it whenever `pueued` starts;
  `systemctl --user disable --now pueue-resume.service` undoes it. jdh8
  had it installed on 2026-12-27; it also unpauses the queue for the other
  projects that share it (poker, tsap-oo). It has not met a real `pueued`
  restart yet.
- **BEN processes across a reboot.** Not covered either way: a reboot kills
  any BEN fleet or server the running task had started; the resumed runner
  starts its own again.

## Risks

- The BEN runner starting its own fleet was untested end to end as of
  2026-12-27; pueue 63 is its first test.
- A failed task does not block the queue (pueue goes on), and every runner is
  resumable with `pueue restart -i ID`.
- 16 Tier-F servers hold about 16 GB of 62 GB and are stopped when the runner
  exits.
- The fleet's temp files go to `~/ben/run/tmp`, removed at stop.
- Disk had 985 GB free on 2026-12-26.
- Other projects share the single pueue slot, so the week is not all ours.

## On return (2027-01-09)

One `/pueue` harvest. What each read owes:

- `smoke-away-knobs`: IDENTICAL on both arms, recorded in the lane notes.
- The two knob A/Bs: read by the rule in each runner's header, a read block
  in the lane note, and a proposal to jdh8; no flip without his call.
- `flip-gate`: the price per cell in `docs/ml-opt-out.md` §6 and a §10 note,
  plus the four-cell worklist.
- `ben-flip-gate`: the paired worth per cell beside the BBA figure in
  `docs/ml-opt-out.md` §6 and a row in `docs/ben-gap-campaign.md`.
- `play-stage1`: each pairing read by the pre-registered rule in the header of
  `scripts/ab-play-stage1.sh`, numbers recorded under "Phase 1 progress" in
  `docs/play-engine-plan.md`; stage 2 is jdh8's call.

Then remove the worktrees under `~/ab/` (including
`~/ab/pons-ben-flip-gate-preflight-early` if still there).
