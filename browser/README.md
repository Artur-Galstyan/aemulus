# aemulus-browser

Show a running [aemulus](https://github.com/Artur-Galstyan/aemulus) lab simulation in the browser.

The library gets the lab model one time from the aemulus sim server, compiles it with
MuJoCo WASM, and draws the joint positions that the server streams, with three.js.

## Use

```js
import { view } from "aemulus-browser";

await view(document.querySelector("canvas"), "http://127.0.0.1:50051");
```

The sim server must accept calls from the page. In development, proxy the
`/aemulus.sim.v1.SimService` path to the sim server and pass `location.origin`.

With Vite, exclude MuJoCo from the dependency optimizer, so that Vite serves its `.wasm` file:

```js
export default {
  optimizeDeps: { exclude: ["@mujoco/mujoco"] },
};
```

## License

[PolyForm Noncommercial License 1.0.0](LICENSE).

Required Notice: Copyright Artur Galstyan (https://github.com/Artur-Galstyan/aemulus)
