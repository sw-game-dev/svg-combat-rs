/* tslint:disable */
/* eslint-disable */

export class Game {
    free(): void;
    [Symbol.dispose](): void;
    /**
     * Initialize the game with a container element
     */
    init(container_id: string): void;
    /**
     * Create a new game instance
     */
    constructor();
    /**
     * Handle keyboard event
     */
    on_key_down(event: KeyboardEvent): void;
    /**
     * Handle mouse click event
     */
    on_mouse_click(event: MouseEvent): void;
    /**
     * Handle mouse move event
     */
    on_mouse_move(event: MouseEvent): void;
    /**
     * Render the game
     */
    render(): void;
    /**
     * Update game state (called each frame)
     */
    update(delta_time: number): void;
}

/**
 * Initialize the web UI system
 */
export function init(): void;

/**
 * Setup panic hook for better error messages in the browser
 */
export function setup_panic_hook(): void;

export type InitInput = RequestInfo | URL | Response | BufferSource | WebAssembly.Module;

export interface InitOutput {
    readonly memory: WebAssembly.Memory;
    readonly __wbg_game_free: (a: number, b: number) => void;
    readonly game_new: () => [number, number, number];
    readonly game_init: (a: number, b: number, c: number) => [number, number];
    readonly game_render: (a: number) => [number, number];
    readonly game_on_mouse_move: (a: number, b: any) => [number, number];
    readonly game_on_mouse_click: (a: number, b: any) => [number, number];
    readonly game_on_key_down: (a: number, b: any) => [number, number];
    readonly game_update: (a: number, b: number) => [number, number];
    readonly init: () => [number, number];
    readonly setup_panic_hook: () => void;
    readonly __wbindgen_exn_store: (a: number) => void;
    readonly __externref_table_alloc: () => number;
    readonly __wbindgen_externrefs: WebAssembly.Table;
    readonly __wbindgen_free: (a: number, b: number, c: number) => void;
    readonly __wbindgen_malloc: (a: number, b: number) => number;
    readonly __wbindgen_realloc: (a: number, b: number, c: number, d: number) => number;
    readonly __externref_table_dealloc: (a: number) => void;
    readonly __wbindgen_start: () => void;
}

export type SyncInitInput = BufferSource | WebAssembly.Module;

/**
 * Instantiates the given `module`, which can either be bytes or
 * a precompiled `WebAssembly.Module`.
 *
 * @param {{ module: SyncInitInput }} module - Passing `SyncInitInput` directly is deprecated.
 *
 * @returns {InitOutput}
 */
export function initSync(module: { module: SyncInitInput } | SyncInitInput): InitOutput;

/**
 * If `module_or_path` is {RequestInfo} or {URL}, makes a request and
 * for everything else, calls `WebAssembly.instantiate` directly.
 *
 * @param {{ module_or_path: InitInput | Promise<InitInput> }} module_or_path - Passing `InitInput` directly is deprecated.
 *
 * @returns {Promise<InitOutput>}
 */
export default function __wbg_init (module_or_path?: { module_or_path: InitInput | Promise<InitInput> } | InitInput | Promise<InitInput>): Promise<InitOutput>;
