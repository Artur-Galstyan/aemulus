import { createClient } from "@connectrpc/connect";
import { createConnectTransport, createGrpcWebTransport } from "@connectrpc/connect-web";
import { Pf400 } from "./gen/sila2/Pf400_pb.js";
import { Pipetting } from "./gen/sila2/Pipetting_pb.js";
import { PlateReader } from "./gen/sila2/PlateReader_pb.js";
import { ShakerController } from "./gen/sila2/ShakerController_pb.js";
import { Starlet } from "./gen/sila2/Starlet_pb.js";
import { SiLAService } from "./gen/sila2/SiLAService_pb.js";
import { TipHandling } from "./gen/sila2/TipHandling_pb.js";
import { SimService } from "./gen/sim/v1/sim_pb.js";

export const services = [Pf400, Starlet, Pipetting, TipHandling, ShakerController, PlateReader];

const SILA = "sila2.org.silastandard.";
const FINISHED = 2; // ExecutionInfo.CommandStatus: finishedSuccessfully = 2, finishedWithError = 3

// Features that can save named positions: position key -> sim joint name.
export const TEACH = {
  Pf400: { z: "j1_z", shoulder: "j2_shoulder", elbow: "j3_elbow", wrist: "j4_wrist" },
};

// Asks the sim server for the devices, then each device for its features and limits.
export async function controls(root, baseUrl, overrides = {}) {
  const sim = createClient(SimService, createConnectTransport({ baseUrl, useBinaryFormat: true }));
  root.append(labBar(sim));
  const { devices } = await sim.listDevices({});
  for (const { name, port } of devices) {
    const transport = createGrpcWebTransport({ baseUrl: `http://127.0.0.1:${port}`, useBinaryFormat: true });
    const sila = createClient(SiLAService, transport);
    const { ImplementedFeatures } = await sila.get_ImplementedFeatures({});
    for (const { value: id } of ImplementedFeatures) {
      const service = services.find((s) => s.name === id.split("/")[2]);
      if (!service) continue;
      const { FeatureDefinition } = await sila.getFeatureDefinition({ FeatureIdentifier: { value: id } });
      const client = createClient(service, transport);
      root.append(panel(service, client, { name, limits: limits(FeatureDefinition.value), overrides }));
      if (TEACH[service.name]) root.append(teach(sim, client, service, name));
    }
  }
}

// Reads "Command.Parameter" -> { min, max } from a feature definition (FDL XML).
export function limits(xml) {
  const doc = new DOMParser().parseFromString(xml, "application/xml");
  const id = (node) => node.querySelector(":scope > Identifier").textContent;
  const out = {};
  for (const command of doc.querySelectorAll("Command")) {
    for (const parameter of command.querySelectorAll(":scope > Parameter")) {
      const value = (tag) => parameter.querySelector(tag)?.textContent;
      out[`${id(command)}.${id(parameter)}`] = {
        min: value("MinimalInclusive") ?? value("MinimalExclusive"),
        max: value("MaximalInclusive") ?? value("MaximalExclusive"),
      };
    }
  }
  return out;
}

export const SPEEDS = [0.5, 1, 2, 5, 10, 60];

// Reset, sim speed, and sim clock for the whole lab.
export function labBar(sim) {
  const reset = el("button", { textContent: "Reset lab" });
  reset.onclick = () => sim.reset({});
  const speed = el(
    "select",
    { title: "Sim seconds per real second" },
    ...SPEEDS.map((v) => el("option", { value: String(v), textContent: `${v}x` })),
  );
  speed.value = "1";
  speed.onchange = () => sim.setSpeed({ speed: Number(speed.value) });
  const clock = el("output");
  (async () => {
    for (;;) {
      try {
        const now = await sim.getTime({});
        clock.value = `t = ${now.time.toFixed(1)} s`;
        const value = String(now.speed);
        if (![...speed.options].some((o) => o.value === value)) {
          speed.append(el("option", { value, textContent: `${value}x` }));
        }
        if (document.activeElement !== speed) speed.value = value;
      } catch (e) {
        clock.value = e.rawMessage ?? e.message;
      }
      await new Promise((resolve) => setTimeout(resolve, 500));
    }
  })();
  return el("div", { className: "lab-bar" }, reset, speed, clock);
}

// Saves the current joints under a name, moves back to a saved name, and shows the YAML for the lab file.
export function teach(sim, client, service, deviceName) {
  const joints = TEACH[service.name];
  const moveJoints = service.methods.find((m) => m.name === "MoveJoints");
  const saved = {};
  const name = el("input", { placeholder: "position name" });
  const save = el("button", { textContent: "Save" });
  const copy = el("button", { textContent: "Copy YAML" });
  const list = el("div", { className: "positions" });
  const yaml = el("pre");
  const status = el("output");

  const render = () => {
    list.replaceChildren(
      ...Object.entries(saved).map(([key, pose]) => {
        const go = el("button", { textContent: key, title: `Move to ${key}` });
        go.onclick = async () => {
          status.value = `moving to ${key}`;
          const params = Object.fromEntries(
            Object.entries(pose).map(([k, v]) => [k[0].toUpperCase() + k.slice(1), { value: v }]),
          );
          status.value = await run(client, moveJoints, service, params).catch((e) => e.rawMessage ?? e.message);
        };
        return go;
      }),
    );
    const line = ([key, pose]) =>
      `      ${key}: { ${Object.entries(pose).map(([k, v]) => `${k}: ${+v.toFixed(6)}`).join(", ")} }`;
    yaml.textContent = ["    positions:", ...Object.entries(saved).map(line)].join("\n");
  };

  save.onclick = async () => {
    const key = name.value.trim();
    if (!key) return;
    try {
      const pose = {};
      for (const [k, joint] of Object.entries(joints)) {
        pose[k] = (await sim.getJoint({ joint: `${deviceName}/${joint}` })).position;
      }
      saved[key] = pose;
      name.value = "";
      status.value = `saved ${key}`;
      render();
    } catch (e) {
      status.value = e.rawMessage ?? e.message;
    }
  };
  copy.onclick = () => navigator.clipboard.writeText(yaml.textContent).then(() => (status.value = "copied"));

  render();
  return el(
    "fieldset",
    { className: "device teach" },
    el("legend", { textContent: `${deviceName}: Positions` }),
    el("div", { className: "row" }, name, save),
    list,
    yaml,
    el("div", { className: "row" }, copy, status),
  );
}

export function panel(service, client, { name = "", limits = {}, overrides = {} } = {}) {
  const legend = name ? `${name}: ${service.name}` : service.name;
  const box = el("fieldset", { className: "device" }, el("legend", { textContent: legend }));
  for (const method of service.methods) {
    if (/_(Info|Result)$/.test(method.name)) continue;
    const render =
      overrides[`${service.name}.${method.name}`] ??
      (method.methodKind === "server_streaming" ? subscription : command);
    box.append(render(client, method, service, limits));
  }
  return box;
}

export function command(client, method, service, limits = {}) {
  const inputs = method.input.fields.map((f) => input(f, limits[`${method.name}.${f.name}`]));
  const status = el("output");
  const button = el("button", { textContent: method.name });
  button.onclick = async () => {
    status.value = "running";
    const params = Object.fromEntries(inputs.map((i) => [i.field.localName, i.read()]));
    try {
      status.value = await run(client, method, service, params);
    } catch (e) {
      status.value = e.rawMessage ?? e.message;
    }
  };
  return el("div", { className: "command" }, button, ...inputs.map((i) => i.el), status);
}

export function subscription(client, method) {
  const out = el("output");
  (async () => {
    try {
      for await (const res of client[method.localName]({})) out.value = show(method.output, res);
    } catch (e) {
      out.value = e.rawMessage ?? e.message;
    }
  })();
  return el(
    "div",
    { className: "subscription" },
    el("span", { textContent: method.name.replace(/^Subscribe_/, "") + " " }),
    out,
  );
}

export function input(field, { min, max } = {}) {
  const type = field.message?.typeName.slice(SILA.length);
  const box = el("input", {
    type: type === "Boolean" ? "checkbox" : "number",
    step: type === "Real" ? "any" : "1",
    placeholder: min != null && max != null ? `${min} to ${max}` : field.name,
  });
  if (min != null) box.setAttribute("min", min);
  if (max != null) box.setAttribute("max", max);
  const read = () => ({
    value: type === "Boolean" ? box.checked : type === "Integer" ? BigInt(box.value || 0) : Number(box.value),
  });
  return { field, el: el("label", { title: field.name }, field.name + " ", box), read };
}

export async function run(client, method, service, params) {
  const res = await client[method.localName](params);
  if (method.output.typeName !== SILA + "CommandConfirmation") return show(method.output, res);
  const sibling = (suffix) => service.methods.find((m) => m.name === method.name + suffix);
  const uuid = res.commandExecutionUUID;
  for await (const info of client[sibling("_Info").localName](uuid)) {
    if (info.commandStatus >= FINISHED) break;
  }
  const result = sibling("_Result");
  return show(result.output, await client[result.localName](uuid));
}

function show(schema, msg) {
  const value = (v) => (typeof v?.value === "number" ? +v.value.toFixed(4) : v?.value);
  const field = (f) => {
    const v = msg[f.localName];
    return `${f.name}=${Array.isArray(v) ? `[${v.map(value).join(", ")}]` : value(v)}`;
  };
  return schema.fields.map(field).join(" ") || "done";
}

function el(tag, props, ...children) {
  const node = Object.assign(document.createElement(tag), props);
  node.append(...children);
  return node;
}
