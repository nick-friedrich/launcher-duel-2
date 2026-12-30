"""Prints a proof file that answers each goal with the automatic prover. usage: goals.py NAME..."""
import sys

names = sys.argv[1:]
print("from RattleGenerated.Prelude use ThisTarget")
print("mod proofs ⦃this_target : ThisTarget⦄ where")
print("from Rattle.pick.crate.needs use")
print(",\n".join(f"  {n}-goal" for n in names))
for n in names:
    print(f"\npub {n} {{𝓁}} : {n}-goal {{𝓁}}\n{n} known = grind_qf")
