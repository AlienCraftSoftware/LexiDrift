"""All steps of the machine learning part. Run `python ML/lexi.py --help`."""

import argparse
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
sys.dont_write_bytecode = True


def main() -> int:
    parser = argparse.ArgumentParser(description="Trains, tests, deploys and refines the model of LexiDrift.")
    parser.add_argument("--recipe", default="bert-tiny", help="a file in ML/recipes")
    steps = parser.add_subparsers(dest="step", required=True)
    steps.add_parser("download", help="get the base model")
    train = steps.add_parser("train", help="train, or go on from the last checkpoint")
    train.add_argument("--again", action="store_true", help="start from the beginning")
    steps.add_parser("eval", help="test the deployed model")
    steps.add_parser("bench", help="measure how fast training and asking are, on the graphics card and the processor")
    deploy = steps.add_parser("deploy", help="put the newest checkpoint into the app, if it is better")
    deploy.add_argument("--stamp", action="store_true", help="only give the deployed model the version of the app")
    for name, about in {
        "refine": "learn from the corrections in a data folder",
        "back": "use the refined model before this one",
        "forget": "delete all refined models",
        "try": "refine with a made-up person",
    }.items():
        step = steps.add_parser(name, help=about)
        step.add_argument("--data", type=Path, required=True, help="the folder with feedback.jsonl")
        if name == "try":
            step.add_argument("--person", default="swaps", help="a person in data/synthetic")
    choice = parser.parse_args()

    from lexidrift_ml import deploy as deploying
    from lexidrift_ml import places
    from lexidrift_ml.download import download
    from lexidrift_ml.train import newest
    from lexidrift_ml.train import train as training
    from RLHF import feedback, refine

    recipe = places.recipe(choice.recipe)
    match choice.step:
        case "download":
            print(f"Ready in {download(recipe)}")
        case "train":
            training(recipe, again=choice.again)
        case "eval":
            model, gate, about = deploying.opened(places.RELEASED)
            print(f"without a model: {deploying.today(about['lang'])}")
            print(f"simple fixer:    {deploying.simple(model, recipe['gate'], about['lang'])}")
            print(f"with the model:  {deploying.tested(model, gate, about['lang'])}")
        case "bench":
            from lexidrift_ml.bench import bench

            bench(recipe)
        case "deploy" if choice.stamp:
            deploying.stamp()
        case "deploy":
            return 0 if deploying.deploy(recipe, newest(recipe)) else 1
        case "refine":
            refine.refine(choice.data)
        case "back":
            refine.back(choice.data)
        case "forget":
            refine.forget(choice.data)
        case "try":
            model, gate, about = deploying.opened(places.RELEASED)
            made = feedback.make_up(model, gate, about["lang"], choice.person, choice.data)
            print(f"{choice.person} corrected it {made} times")
            if refine.refine(choice.data):
                for name, folder in {"before": places.RELEASED, "after": refine.current(choice.data)}.items():
                    model, gate, _ = deploying.opened(folder)
                    own = refine.swaps(feedback.read(choice.data, model.words, model.most, about["lang"]))
                    result = deploying.tested(model, gate, about["lang"], choice.person, own)
                    print(f"test sentences of {choice.person}, {name}: {result}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
