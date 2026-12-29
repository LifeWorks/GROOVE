"""Command dispatch for the optional installed components."""
import argparse
from .trajectory import Trajectory


def main(argv=None):
    parser = argparse.ArgumentParser(prog="groove")
    actions = parser.add_subparsers(dest="command", required=True)
    from . import migrate
    migrate.arguments(actions)
    gui = actions.add_parser("gui", aliases=["studio"], help="Open the Qt desktop or the Tk input editor")
    gui.add_argument("path", nargs="?", help="A run directory or input file")
    gui.add_argument("--tk", action="store_true", help="Open the Tk input editor")
    gui.add_argument("--out", help="New directory for the Tk editor")
    gui.add_argument("--seed", type=int, help="Initial simulation seed")
    gui.add_argument("--coordinates", help="Initial coordinates for the new run")
    movie = actions.add_parser("movie", help="Write GIF or MP4 from saved PDB or XYZ frames")
    convert = actions.add_parser("convert")
    sim = convert.add_subparsers(dest="format", required=True).add_parser("simularium")
    for view in (movie, sim):
        view.add_argument("run", help="Run directory or its DATA directory")
        view.add_argument("--model", help="Explicit path to the original .inp file")
        view.add_argument("--out", required=True, help="New output file")
    sim.add_argument("--json", action="store_true", help="Write the text representation")
    movie.add_argument("--source", choices=["auto", "pdb", "xyz"], default="auto")
    movie.add_argument("--size", type=int, nargs=2, metavar=("WIDTH", "HEIGHT"), default=[800, 800])
    movie.add_argument("--fps", type=float, default=10.)
    movie.add_argument("--stride", type=int, default=1)
    movie.add_argument("--frames-dir", help="Also save lossless PNG frames to a new directory")
    movie.add_argument("--view", type=float, nargs=2, default=[35., 25.], metavar=("AZ", "EL"))
    movie.add_argument("--no-box", action="store_true")
    movie.add_argument("--no-time", action="store_true")
    movie.add_argument("--legend", action="store_true")
    options = parser.parse_args(argv)
    try:
        if options.command == "migrate":
            return migrate.run(options)
        if options.command in ("gui", "studio"):
            from .desktop import desktop
            return desktop(options)
        run = Trajectory(options.run, model=options.model)
        if options.command == "convert":
            return run.simularium(options.out, format="json" if options.json else "binary")
        if min(options.size) < 1 or options.fps <= 0 or options.stride < 1:
            parser.error("size, fps and stride must be positive")
        return run.movie(options.out, source=options.source, fps=options.fps,
                         size=tuple(options.size), frame_stride=options.stride,
                         view=tuple(options.view), frames_dir=options.frames_dir,
                         show_box=not options.no_box, show_time=not options.no_time,
                         show_legend=options.legend, progress=False)
    except (ImportError, OSError, ValueError, RuntimeError) as error:
        parser.error(str(error))


if __name__ == "__main__":
    result = main()
    if result is not None:
        print(result)
