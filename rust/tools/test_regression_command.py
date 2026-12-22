"""Exercise solver command reconstruction without invoking PBS."""
import csv
from pathlib import Path
import re
from tempfile import TemporaryDirectory
from unittest import TestCase, main

import regression_command as commands

REVISION = "1a"*20


class SolverCommands(TestCase):
    @classmethod
    def setUpClass(cls):
        cls.plan = commands.plan()

    def build(self, name, **inputs):
        return commands.command(self.plan[name], "maggard", REVISION, inputs)

    def test_original_and_current_ids_are_separate(self):
        args = self.build("history_compare_join", LONG_JOB="999.bcm11")
        self.assertIn("LONG_JOB=999.bcm11,BEFORE_JOB=316853.bcm11", args[6])
        self.assertEqual(args[-1], "rust/pbs/history_compare.pbs")
        self.assertEqual(self.build("downstream", LONG_JOB="999.bcm11")[6], "LONG_JOB=999.bcm11")

    def test_recorded_and_default_inputs_can_be_replaced(self):
        args = self.build("contact_states_forms", SPHERE_JOB="1.bcm11",
                          SPHERE_BUILD="2.bcm11", SPHERE_MAIN="3.bcm11")
        self.assertIn("REFERENCE_JOB=316507.bcm11,SPHERE_JOB=1.bcm11", args[6])
        self.assertTrue(args[6].endswith("SPHERE_BUILD=2.bcm11,SPHERE_MAIN=3.bcm11"))

    def test_incomplete_and_unknown_inputs(self):
        with self.assertRaisesRegex(ValueError, "THREAD_JOB"):
            self.build("thread_chain", RAYON_JOB="9.bcm11")
        with self.assertRaisesRegex(ValueError, "numeric PBS ID"):
            self.build("continuation", SERIAL_PACKAGE="package")
        with self.assertRaisesRegex(ValueError, "unexpected"):
            self.build("serial_ci", DRIVER="1.bcm11")
        with self.assertRaisesRegex(ValueError, "full solver"):
            commands.command(self.plan["serial_ci"], "maggard", "abc", {})

    def test_limits_for_expensive_jobs(self):
        for test in ("gui_parallel_mixed", "contact_edits_mpi"):
            self.assertEqual(self.plan[test]["limit"], "00:45:00")
        self.assertEqual(self.plan["domain_fiber"]["limit"], "01:30:00")

    def test_round_trip_all_scripts(self):
        queue, receipts, parents = [], [], {}
        with TemporaryDirectory() as temp:
            root = Path(temp)
            for i, (name, row) in enumerate(self.plan.items(), 1):
                group = ""
                if i > 265:
                    group = "hybrid" if name.startswith("hybrid") else (
                        "chains" if name == "thread_chain" else "threads")
                inputs = {key:parents[parent] for key, parent in re.findall(r"(\w+)=@(\w+)", row["variables"])
                          if parent!="candidate"}
                args = self.build(name, **inputs)
                self.assertNotIn("@", args[6])
                self.assertTrue((commands.rust.parent / args[7]).is_file())
                parents[name] = f"{i}.bcm11"
                item = dict(job=str(i), test=name, queue=args[2])
                run = dict(**item, script=args[7], variables=args[6])
                record = dict(**item, limit=args[4].split("=")[1], state="F", ended="done", exit="0")
                if not group:
                    queue.append(run)
                    receipts.append(record)
                folder = root/group
                folder.mkdir(exist_ok=True)
                for filename, entry in (("queue.tsv", run), ("receipts.tsv", record)):
                    path = folder/filename
                    first = not path.exists()
                    with path.open("a") as f:
                        writer = csv.DictWriter(f, fieldnames=list(entry), delimiter="\t", lineterminator="\n")
                        if first:
                            writer.writeheader()
                        writer.writerow(entry)
            self.assertEqual(len(parents), 272)
            commands.candidate.verify(queue, receipts, REVISION)
            commands.check_recorded(root)
            file = root/"chains/queue.tsv"
            file.write_text(file.read_text().replace("THREAD_JOB=", "THREAD_JOB=77"))
            with self.assertRaisesRegex(AssertionError, "thread_chain"):
                commands.check_recorded(root)


if __name__ == "__main__":
    main()
