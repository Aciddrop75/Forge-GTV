# The Forge GTV - Copyright (C) 2026 [TFG]Aciddrop
# SPDX-License-Identifier: GPL-3.0-or-later
# This program comes with ABSOLUTELY NO WARRANTY; see the LICENSE file.
#
# Runs a command in a pseudo-terminal, types the given answers at its prompts and writes everything it printed to a file,
# so the guide pictures show REAL output (see tools/term_shots.js). Usage:
#   python3 tools/capture_cli.py '{"argv": ["./installer"], "answers": ["", "3", "", "2"], "cwd": "/home/me/Downloads",
#                                  "env": {"HOME": "/home/me"}, "uid": 1000, "out": "/tmp/installer.txt"}'
import os, pty, sys, time, select, re, json, subprocess, shutil
# Run a command in a pseudo-terminal, answer prompts, return the text exactly as printed.
def run(argv, answers, cwd, env=None, timeout=25, uid=None):
    pid, fd = pty.fork()
    if pid == 0:
        os.chdir(cwd)
        if uid is not None:
            os.setgid(uid); os.setuid(uid)
        e = dict(os.environ); e.update(env or {}); e['TERM'] = 'dumb'
        os.execvpe(argv[0], argv, e)
    buf = b''; answers = list(answers); last = time.time(); sent_at = 0
    while True:
        r, _, _ = select.select([fd], [], [], 0.4)
        if r:
            try: d = os.read(fd, 4096)
            except OSError: break
            if not d: break
            buf += d; last = time.time()
        else:
            # idle: if the output ends with a prompt, send the next answer
            txt = buf.decode('utf-8', 'replace')
            if answers and time.time() - last > 0.5 and re.search(r'(\]: |\[Y/n\]|\[y/N\]|Choose \[\d\]: |\? )$', txt.rstrip('\n') if False else txt):
                a = answers.pop(0); os.write(fd, (a + '\n').encode()); last = time.time()
        if time.time() - last > timeout: break
    try: os.waitpid(pid, 0)
    except Exception: pass
    return buf.decode('utf-8', 'replace').replace('\r\n', '\n')
if __name__ == '__main__':
    spec = json.loads(sys.argv[1])
    out = run(spec['argv'], spec.get('answers', []), spec['cwd'], spec.get('env'), uid=spec.get('uid'))
    open(spec['out'], 'w').write(out)
    print(out)
