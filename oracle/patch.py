"""Copies the original client for GameOracle: opens it up, and cuts the ties to the clock, the network and the screen."""
import re
import shutil
import sys
from pathlib import Path

source, target = map(Path, sys.argv[1:])
shutil.rmtree(target, ignore_errors=True)
shutil.copytree(source, target)
EDITS = {
    "GameConnection": [
        ("System.currentTimeMillis()", "GameOracle.clock"),
        ("ex.printStackTrace();", ""),
        ("Thread.sleep(2000L)", ""),
        ("Thread.sleep(5000L)", ""),
        # The original logs out even after a retry that worked. The Rust client keeps the connection.
        ("            login(username, password, reconnecting);\n", "            login(username, password, reconnecting);\n            return;\n"),
        ("new ClientStream(createSocket(server, port), this)", "GameOracle.connect()"),
    ],
    "GameShell": [
        ("private void loadJagex() {", """void loadJagexFonts() {
        byte buff[] = readDataFile("fonts" + Version.FONTS + ".jag", "Game fonts", 5);
        String[] names = {"h11p", "h12b", "h12p", "h13b", "h14b", "h16b", "h20b", "h24b"};
        for (int i = 0; i < 8; i++) Surface.createFont(Utility.loadData(names[i] + ".jf", 0, buff), i);
    }

    private void loadJagex() {"""),
    ],
    "Surface": [("g.drawImage(image, x, y, this);", "")],
    # The original calls players "null" until their names arrive.
    "GameCharacter": [("public String name;", 'public String name = "";')],
    # Only picks which cached shading to replace. The Rust client keeps all of it, so it draws no number here.
    "Scene": [("Math.random()", "GameOracle.shading.nextDouble()")],
    # The Rust client keeps every texture ready instead of 18.
    "mudclient": [
        ("GameData.textureCount, 7, 11", "GameData.textureCount, GameData.textureCount, GameData.textureCount"),
        ("gameHeight + 12, 4000, this", "gameHeight + 12, 4000, null"),
    ],
}
for name, edits in EDITS.items():
    path = target / f"{name}.java"
    text = path.read_text(encoding="utf-8")
    for old, new in edits:
        assert text.count(old) == 1, (name, old, text.count(old))
        text = text.replace(old, new)
    path.write_text(re.sub(r"(?m)^(\s*)private ", r"\1", text), encoding="utf-8")
for name in ["ClientStream", "StreamAudioPlayer"]:
    (target / f"{name}.java").unlink()
