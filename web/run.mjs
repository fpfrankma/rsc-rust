// Runs a WebAssembly build of a program or test under Node, with this folder as its files: node run.mjs <program> [argument]...
import { readFile } from "node:fs/promises";
import { WASI } from "node:wasi";
import { java } from "./java.mjs";

const [program, ...args] = process.argv.slice(2);
const wasi = new WASI({ version: "preview1", args: [program, ...args], env: process.env, preopens: { ".": process.cwd() }, returnOnExit: true });
const module = await WebAssembly.compile(await readFile(program));
let instance;
instance = await WebAssembly.instantiate(module, { ...wasi.getImportObject(), java: java(() => instance.exports) });
process.exitCode = wasi.start(instance);
