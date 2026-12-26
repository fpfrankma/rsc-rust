// The worker with the server in it. Accounts are kept in the browser, one text each, and so is the server's key.
import { Program } from "./program.mjs";

const TICK = 640;
/** Everybody is saved this often, in ticks, in case the page is closed without logging out. */
const SAVE = 25;
/** After a longer pause than this many ticks the world goes on from where it was, instead of catching up. */
const MAX_BEHIND = 5;

const done = (request) => new Promise((resolve, reject) => {
    request.onsuccess = () => resolve(request.result);
    request.onerror = () => reject(request.error);
});
const opening = indexedDB.open("rsc-rust", 1);
opening.onupgradeneeded = () => opening.result.createObjectStore("files");
const database = await done(opening);
const store = () => database.transaction("files", "readwrite").objectStore("files");
/** Over once it is really kept: where there is no space, only the end of the transaction may tell. */
const save = (name, text) => new Promise((resolve, reject) => {
    const files = store();
    files.transaction.oncomplete = resolve;
    files.transaction.onabort = () => reject(files.transaction.error);
    files.put(text, name);
});

/** The newest version of each account that is not kept yet, by its name in the store. */
const unsaved = new Map();
let failing = false;

/** Tries each once a tick until it is kept. One that fails holds up nobody else, and the game goes on. */
function saveAll() {
    for (const [name, version] of unsaved) {
        if (version.busy) continue;
        version.busy = true;
        save(name, version.text).then(() => {
            if (unsaved.get(name) === version) unsaved.delete(name);
            if (failing && !unsaved.size) {
                failing = false;
                postMessage({ warning: "" });
            }
        }, (error) => {
            version.busy = false;
            if (failing) return;
            failing = true;
            postMessage({ warning: `Not saved, trying again. Keep this page open. ${error}` });
        });
    }
}

let server;
const clients = new Set();

/** Passes on what the server has for a client. */
function answer(client) {
    const bytes = server.take("server_take", client);
    if (bytes.length) postMessage({ to: client, bytes }, [bytes.buffer]);
    if (!server.exports.server_has(client)) {
        clients.delete(client);
        postMessage({ over: client });
    }
}

let ticks = 0;
let saveNow = false;
function tick() {
    server.exports.server_tick(saveNow || ++ticks % SAVE === 0);
    saveNow = false;
    clients.forEach(answer);
    for (let account; (account = server.takeText("server_saved"));) {
        unsaved.set(`account ${account.slice(0, account.indexOf("\n"))}`, { text: account, busy: false });
    }
    saveAll();
    const problems = server.takeText("server_problems");
    if (problems) console.error(problems);
}

let due;
function run() {
    try {
        const now = performance.now();
        if (now > due + TICK * MAX_BEHIND) due = now;
        while (due <= now) {
            due += TICK;
            tick();
        }
        setTimeout(run, due - performance.now());
    } catch (error) {
        postMessage({ problem: `The server stopped: ${error}` });
        throw error;
    }
}

const messages = {
    async start({ module, files, members }) {
        const program = await Program.start(module, files);
        let keys = await done(store().get("server.key"));
        if (!keys) await save("server.key", keys = program.takeText("server_keys"));
        for (const account of await done(store().getAll(IDBKeyRange.bound("account ", "account:")))) program.check("server_account", account);
        program.check("server_start", keys, members);
        server = program;
        due = performance.now();
        run();
        postMessage({ ready: keys });
    },
    connect({ client }) {
        clients.add(client);
        server.exports.server_connect(client);
    },
    send({ client, bytes }) {
        if (!clients.has(client)) return;
        server.give("server_receive", bytes, client);
        answer(client);
    },
    close({ client }) {
        clients.delete(client);
        server.exports.server_close(client);
    },
    save() { saveNow = true; },
};
onmessage = ({ data }) => Promise.resolve(messages[data.what](data)).catch((error) => postMessage({ problem: String(error) }));
postMessage({ here: true });
