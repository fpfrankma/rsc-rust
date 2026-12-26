// The page: the client's picture, sound, mouse and keys, and the worker with the server.
import { Program } from "./program.mjs";

const [WIDTH, HEIGHT, TICK] = [512, 346, 20];
/** After a longer pause than this many ticks the game goes on from where it was, instead of catching up. */
const MAX_BEHIND = 50;
const KEYS = { Backspace: 0x110000, Enter: 0x110001, Tab: 0x110002, ArrowLeft: 0x110003, ArrowRight: 0x110004, F1: 0x110005 };

const canvas = document.querySelector("canvas");
const say = (text) => {
    document.querySelector("p").textContent = text;
    document.body.classList.toggle("playing", !text);
};

async function load(name) {
    const answer = await fetch(name);
    if (!answer.ok) throw new Error(`${name}: ${answer.status}`);
    return answer;
}

/** Plays 16-bit samples, 8000 a second, in place of the sound before. */
const speaker = {
    play(bytes) {
        if (!this.context) return;
        const samples = new Int16Array(bytes.buffer);
        const sound = this.context.createBuffer(1, samples.length, 8000);
        sound.getChannelData(0).set(Float32Array.from(samples, (sample) => sample / 32768));
        this.source?.stop();
        this.source = new AudioBufferSourceNode(this.context, { buffer: sound });
        this.source.connect(this.context.destination);
        this.source.start();
    },
};

/** Browsers allow sound once the player has done something. */
const allowSound = () => { speaker.context ??= new AudioContext(); };

function listen(events) {
    const at = (event) => {
        const box = canvas.getBoundingClientRect();
        const place = (from, size, dots) => Math.max(0, Math.min(dots - 1, Math.floor((from / size) * dots)));
        return [place(event.clientX - box.left, box.width, WIDTH), place(event.clientY - box.top, box.height, HEIGHT)];
    };
    addEventListener("mousemove", (event) => events.push(["client_mouse", ...at(event)]));
    canvas.addEventListener("mousedown", (event) => {
        allowSound();
        if (event.button !== 1) events.push(["client_press", ...at(event), event.button === 2]);
    });
    addEventListener("mouseup", (event) => events.push(["client_release", ...at(event)]));
    canvas.addEventListener("contextmenu", (event) => event.preventDefault());
    const key = (event, down) => {
        const code = KEYS[event.key] ?? ([...event.key].length === 1 ? event.key.codePointAt(0) : undefined);
        // Leaves the browser its own shortcuts.
        if (code === undefined || ((event.ctrlKey || event.metaKey) && !event.getModifierState("AltGraph"))) return;
        event.preventDefault();
        allowSound();
        events.push(["client_key", code, down]);
    };
    addEventListener("keydown", (event) => key(event, true));
    addEventListener("keyup", (event) => key(event, false));
    addEventListener("blur", () => events.push(["client_key", KEYS.ArrowLeft, false], ["client_key", KEYS.ArrowRight, false]));
}

function play(game, stopped) {
    const events = [];
    listen(events);
    const picture = canvas.getContext("2d", { alpha: false });
    let due = performance.now();
    const go = () => {
        if (stopped()) return false;
        const now = performance.now();
        if (now > due + TICK * MAX_BEHIND) due = now;
        while (due <= now) {
            due += TICK;
            // A press and its release in one go would never be seen, so what follows a press waits for the next tick.
            for (let event; (event = events.shift());) {
                const [name, ...more] = event;
                game.exports[name](...more);
                if (name === "client_press" || (name === "client_key" && more[1])) break;
            }
            game.exports.client_tick();
        }
        const sound = game.take("client_sound");
        if (sound.length) speaker.play(sound);
        return true;
    };
    const draw = () => {
        if (!go()) return;
        const at = game.exports.client_draw();
        // Only now, as drawing may have made the memory larger, which replaces the buffer.
        const dots = new Uint8ClampedArray(game.exports.memory.buffer, at, WIDTH * HEIGHT * 4);
        picture.putImageData(new ImageData(dots, WIDTH, HEIGHT), 0, 0);
        requestAnimationFrame(draw);
    };
    requestAnimationFrame(draw);
    // Pages in the background draw nothing, but the game goes on.
    setInterval(() => document.hidden && go(), 500);
}

async function main() {
    // Two servers would write over each other's accounts.
    const alone = await new Promise((resolve) => {
        navigator.locks.request("rsc-rust", { ifAvailable: true }, (lock) => {
            resolve(Boolean(lock));
            return lock && new Promise(() => {});
        });
    });
    if (!alone) throw new Error("The game is already open in another tab.");

    const members = new URLSearchParams(location.search).get("world") !== "free";
    const [module, files] = await Promise.all([
        load("rsc_web.wasm").then((answer) => WebAssembly.compileStreaming(answer)),
        load("files.pack").then((answer) => answer.arrayBuffer()),
    ]);
    say("Starting the world…");

    const worker = new Worker(new URL("server.mjs", import.meta.url), { type: "module" });
    let [client, game, failed] = [0, null, false];
    const tell = (what, more, given) => worker.postMessage({ what, ...more }, given);
    const keys = await new Promise((resolve, reject) => {
        worker.onerror = (event) => reject(new Error(event.message || "The server did not start."));
        worker.onmessage = ({ data }) => {
            if (data.here) tell("start", { module, files, members });
            if (data.ready) resolve(data.ready);
            if (data.to === client && data.bytes) game.give("client_receive", data.bytes);
            if (data.over === client && client) game.exports.client_over();
            if (data.warning !== undefined) document.querySelector("output").textContent = data.warning;
            if (data.problem) {
                failed = true;
                say(data.problem);
                reject(new Error(data.problem));
            }
        };
    });
    game = await Program.start(module, files, {
        connect() {
            if (client) tell("close", { client });
            tell("connect", { client: ++client });
        },
        send: (bytes) => tell("send", { client, bytes }, [bytes.buffer]),
    });
    game.check("client_start", keys, members, BigInt(Date.now()));
    document.addEventListener("visibilitychange", () => document.hidden && tell("save"));
    say("");
    play(game, () => failed);
}

addEventListener("error", ({ message }) => say(message));
main().catch((error) => {
    console.error(error);
    say(error.message);
});
