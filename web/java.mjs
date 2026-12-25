// Exceptions for the WebAssembly build. Rust cannot unwind there yet, but JavaScript can: see crates/rsc-java/src/error.rs.
const thrown = new Error("thrown by the program and caught by nothing");

/** What the program imports as "java". `exports` gives the instance's exports once it is there. */
export const java = (exports) => ({
    raise() { throw thrown; },
    /** Runs a function of the program. Says 0 when it returned, 1 when it threw, and 2 when it broke off with a panic. */
    attempt(code, data) {
        const { __stack_pointer: stack, __indirect_function_table: table } = exports();
        const top = stack.value;
        try {
            table.get(code)(data);
            return 0;
        } catch (error) {
            if (error !== thrown && !(error instanceof WebAssembly.RuntimeError)) throw error;
            stack.value = top;
            return error === thrown ? 1 : 2;
        }
    },
});
