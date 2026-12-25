// Starts the WebAssembly program, once for the page and once for the server.
import { java } from "./java.mjs";

/** The few things that Rust's standard library wants from a system. */
const system = (memory, log) => {
    const view = () => new DataView(memory().buffer);
    let line = "";
    const decoder = new TextDecoder();
    return {
        random_get(to, length) {
            crypto.getRandomValues(new Uint8Array(memory().buffer, to, length));
            return 0;
        },
        clock_time_get(_clock, _precision, to) {
            view().setBigUint64(to, BigInt(Date.now()) * 1_000_000n, true);
            return 0;
        },
        environ_sizes_get(count, size) {
            view().setUint32(count, 0, true);
            view().setUint32(size, 0, true);
            return 0;
        },
        environ_get: () => 0,
        fd_write(_file, parts, count, written) {
            let size = 0;
            for (let i = 0; i < count; i++) {
                const [at, length] = [0, 4].map((offset) => view().getUint32(parts + i * 8 + offset, true));
                line += decoder.decode(new Uint8Array(memory().buffer, at, length), { stream: true });
                size += length;
            }
            const lines = line.split("\n");
            line = lines.pop();
            lines.forEach((line) => log(line));
            view().setUint32(written, size, true);
            return 0;
        },
        proc_exit(code) { throw new Error(`the program ended with ${code}`); },
    };
};

export class Program {
    /** `page` is what the client calls: `connect()` and `send(bytes)`. */
    static async start(module, files, page) {
        const program = new Program();
        const instance = await WebAssembly.instantiate(module, {
            java: java(() => program.exports),
            page: { connect: () => page.connect(), send: (at, length) => page.send(program.bytes(at, length)) },
            wasi_snapshot_preview1: system(() => program.exports.memory, console.error),
        });
        program.exports = instance.exports;
        program.exports._initialize?.();
        program.check("take_files", files);
        return program;
    }

    /** A copy of some of the program's memory. */
    bytes(at, length) {
        return new Uint8Array(this.exports.memory.buffer, at, length).slice();
    }

    /** Calls a function that takes bytes or text, and other things after that. */
    give(name, what, ...more) {
        const bytes = typeof what === "string" ? new TextEncoder().encode(what) : new Uint8Array(what);
        const at = this.exports.room(bytes.length);
        new Uint8Array(this.exports.memory.buffer, at, bytes.length).set(bytes);
        return this.exports[name](...more);
    }

    /** Calls a function that leaves bytes. */
    take(name, ...more) {
        const length = this.exports[name](...more);
        return this.bytes(this.exports.buffer(), length);
    }

    takeText(name, ...more) {
        return new TextDecoder().decode(this.take(name, ...more));
    }

    /** Calls a function that takes bytes or text and leaves an error, if there is one. */
    check(name, what, ...more) {
        const length = this.give(name, what, ...more);
        if (length) throw new Error(new TextDecoder().decode(this.bytes(this.exports.buffer(), length)));
    }
}
