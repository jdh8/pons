# The unattended week, 2027-01-01 to 2027-01-08

jdh8 is away 2027-01-01..08. Nobody can decide, sign (the YubiKey travels),
or push that week. This document is the plan for what `zoo` (16 cores, one
pueue slot shared with other projects) runs, why, how to launch it, and what
is owed on return. A later agent session will follow it on 2026-12-29/30 with
no other context, so it is self-contained and exact.

## Principle

Queue only measurements whose every arm is already authored. No chained flips
(each needs jdh8's call), nothing that needs a signature or a push, and
nothing net-related (the freeze, `docs/ml-opt-out.md` §3). Every run is
independent of the others: each is frozen from `main` as it stands at queue
time by `scripts/queue-ab.sh`, and none stacks on another's result.

## The queue

| order | pueue label | runner | boards per arm per cell | cells | expected hours | what it answers |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | `ben-flip-gate-preflight` | `scripts/ab-ben-flip-gate.sh` | 64 | none | minutes plus the build | does the BEN fleet start unattended and does the pair score; look at it before leaving |
| 2 | `smoke-away-knobs` | `scripts/smoke-identity.sh` | 400,000 (seed 1) | both arms | under an hour | the two new knobs and their refactor leave `american()` and `american_instinct()` byte-identical |
| 3 | `overcall-raise-to-five` | `scripts/ab-overcall-raise-to-five.sh` | 1,638,400 | none ns ew both | about 5 | the five-level raise of partner's overcall over RHO's four-level bid |
| 4 | `opener-reopening-double-two` | `scripts/ab-opener-reopening-double-two.sh` | 1,638,400 | four cells | about 5 | opener's reopening double of a two-level overcall on shortness |
| 5 | `flip-gate` | `scripts/ab-flip-gate.sh` | 1,638,400 | four cells | about 3.5 | the flip gate of `docs/ml-opt-out.md` §6 as a dress rehearsal vs BBA |
| 6 | `play-stage1` | `scripts/ab-play-stage1.sh` | 256 boards a pairing (10 pairings) | none | ~24 (6 without BEN: 2 to 3 h; 4 with BEN: ~5 h each through one server at ~75 s/board) | Stage 1 of the card-play tournament (`docs/play-engine-plan.md`, phase 1): round robin of pons Monte-Carlo, bridge-rulebot, bgadll-cpp, EPBot and BEN. |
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
- Whatever the twentieth anchor (pueue 51) and the four A/Bs queued on
  2026-12-26 (pueue 53 to 56) surface: read them first; a lane authored from
  them gets one `q` line in the queue script.

## Launch checklist (2026-12-30 or 31)

1. Harvest everything finished on pueue (the `/pueue` skill) and commit the
   reads.
2. Sign and push `main` (`/sign`); the key leaves with jdh8.
3. Commit or drop any uncommitted hunks: `scripts/queue-ab.sh` freezes dirty
   files into every worktree.
4. Add a `q` line to `scripts/away-queue-2027-01.sh` for any lane authored
   since 2026-12-26, above the flip gate.
5. Run `scripts/away-queue-2027-01.sh -n` to print the commands, then
   `scripts/away-queue-2027-01.sh` to queue them.
6. When `ben-flip-gate-preflight` has run: its log
   `ab-results/ben-flip-gate-preflight.log` ends `idle-run: ... exited 0`,
   `ab-results/ben-flip-gate-preflight/diff.ladder.vs.net.none.plain.txt`
   exists, and `scripts/ben-servers.sh status` prints nothing (the runner
   stopped the fleet it started). If it failed, fix it or `pueue remove` the
   `ben-flip-gate` task; the BBA runs do not depend on it.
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
dirty files included. Nobody is there for step 6 (checking the preflight); a
failed preflight does not block the BBA runs, and the long `ben-flip-gate`
then fails fast the same way.

- **Reboot before launch.** `atd` is an enabled system service with its spool
  on disk, so the job survives. A job whose scheduled time passed while the
  box was down runs when `atd` starts.
- **Reboot after launch.** pueue keeps its state on disk and `pueued` is an
  enabled user unit with lingering on, so the queue comes back. However, pueue
  4.0.5 marks the task that was running `Killed` and, when any task is still
  queued, pauses the group ("to prevent unwanted execution", `restore_state`
  in its source), so the queue then waits for a human.
- **Automatic resume (opt-in, not installed).** `scripts/pueue-resume.sh`
  undoes that: it restarts in place each task under `~/ab/` that `pueued`
  killed in the last 15 minutes (the runners are resumable per cell or per
  pairing) and starts the groups. `scripts/pueue-resume.sh --install` writes
  and enables a user unit that runs it whenever `pueued` starts;
  `systemctl --user disable --now pueue-resume.service` undoes it. As of
  2026-12-27 it is NOT installed: it also unpauses the queue for the other
  projects that share it (poker, tsap-oo), so installing it is jdh8's call.
- **BEN processes across a reboot.** Not covered either way: a reboot kills
  any BEN fleet or server the running task had started; the resumed runner
  starts its own again.

## Risks

- The BEN runner starting its own fleet is new and untested end to end as of
  2026-12-26, hence the preflight.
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

Then remove the worktrees under `~/ab/`.
