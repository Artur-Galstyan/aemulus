import { createClient } from "@connectrpc/connect";
import { createConnectTransport, createGrpcWebTransport } from "@connectrpc/connect-web";
import { Pf400 } from "./gen/sila2/Pf400_pb.js";
import { Pipetting } from "./gen/sila2/Pipetting_pb.js";
import { ShakerController } from "./gen/sila2/ShakerController_pb.js";
import { Starlet } from "./gen/sila2/Starlet_pb.js";
import { SiLAService } from "./gen/sila2/SiLAService_pb.js";
import { TipHandling } from "./gen/sila2/TipHandling_pb.js";
import { SimService } from "./gen/sim/v1/sim_pb.js";

export const services = [Pf400, Starlet, Pipetting, TipHandling, ShakerController];

const SILA = "sila2.org.silastandard.";
const FINISHED = 2; // ExecutionInfo.CommandStatus: finishedSuccessfully = 2, finishedWithError = 3

// Asks the sim server for the devices, then each device for its features and limits.
export async function controls(root, baseUrl, overrides = {}) {
  const sim = createClient(SimService, createConnectTransport({ baseUrl, useBinaryFormat: true }));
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
  return schema.fields.map((f) => `${f.name}=${msg[f.localName]?.value}`).join(" ") || "done";
}

function el(tag, props, ...children) {
  const node = Object.assign(document.createElement(tag), props);
  node.append(...children);
  return node;
}
