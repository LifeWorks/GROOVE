cd "$run"
export HOME=$run/home XDG_RUNTIME_DIR="$run/tmp/runtime" LIBGL_ALWAYS_SOFTWARE=1
mkdir -m 700 "$XDG_RUNTIME_DIR"
export python=$repo/target/pbs/378386.bcm11/python/bin/python
export LD_LIBRARY_PATH="$LD_LIBRARY_PATH:$repo/target/pbs/378390.bcm11/x11/lib"
cp -r "$repo/target/pbs/378387.bcm11/media/replicas/1" replay
mkdir model
cd model
xvfb-run -a -s '-screen 0 1600x1024x24 +extension GLX' "$python" -Bu - <<'PY'
from unittest.mock import patch
import tkinter as tk
from tkinter import ttk, messagebox
from pathlib import Path
from ionerdss.nerdss_guis.gui import gui
import groove
mainloop=tk.Tk.mainloop
def exercise(root):
    def click():
        try:
            book=next(w for w in root.winfo_children() if isinstance(w,ttk.Notebook))
            book.select(2)
            page=root.nametowidget(book.select())
            for row,text in [(0,'A'),(1,'2'),(10,'s: 1 0 0'),(11,'com s')]:
                e,=page.grid_slaves(row=row,column=1)
                e.delete(0,tk.END)
                e.insert(0,text)
            page.grid_slaves(row=13)[0].invoke()
            next(w for w in root.winfo_children() if isinstance(w,tk.Button)).invoke()
            print(Path('A.mol').read_text())
            try: print('check_model result',groove.check_model(Path('parms.inp')))
            except Exception as error: print(type(error),error)
        finally: root.destroy()
    root.after(100,click)
    mainloop(root)
with patch.object(tk.Tk,'mainloop',exercise),patch.object(messagebox,'showinfo',print),patch.object(messagebox,'showerror',print):
    gui()
from ionerdss.nerdss_guis.nerdss import PDBMoviePlayer
from PyQt6.QtWidgets import QApplication
app=QApplication([])
Path('../replay/PDB').symlink_to('DATA/PDB')
player=PDBMoviePlayer(path='../replay')
player.show()
app.processEvents()
print('Original',player.pdb_files)
for i in range(2):
    player.update_frame()
    print(i,player.labelMovie.text())
player.close()
app.processEvents()
PY
