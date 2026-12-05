import { create, createFileRegistry } from "@bufbuild/protobuf";
import { FileDescriptorProtoSchema } from "@bufbuild/protobuf/wkt";
import { file_sila2_SiLAFramework } from "./gen/sila2/SiLAFramework_pb.js";

const FRAMEWORK = "sila2/SiLAFramework.proto";
const SILA = ".sila2.org.silastandard.";
const OPTIONAL = 1, REPEATED = 3, MESSAGE = 11;

const kid = (node, tag) => node && [...node.children].find((c) => c.localName === tag);
const kids = (node, tag) => [...node.children].filter((c) => c.localName === tag);
const text = (node, tag) => kid(node, tag).textContent.trim();

// Builds the gRPC service of a SiLA feature from its FDL, with the rules of xslt/fdl2proto.xsl.
// ponytail: Metadata is skipped, no feature uses it yet.
export function featureService(fdl) {
  const feature = new DOMParser().parseFromString(fdl, "application/xml").documentElement;
  const id = text(feature, "Identifier");
  const version = feature.getAttribute("FeatureVersion").split(".")[0];
  const category = feature.getAttribute("Category") ?? "none";
  const pkg = `sila2.${feature.getAttribute("Originator")}.${category}.${id.toLowerCase()}.v${version}`;

  const isList = (dt) => !!kid(dt, "List") || (!!kid(dt, "Constrained") && isList(kid(kid(dt, "Constrained"), "DataType")));
  const typeName = (dt, parent, name) => {
    if (kid(dt, "Basic")) return SILA + text(dt, "Basic");
    if (kid(dt, "Constrained")) return typeName(kid(kid(dt, "Constrained"), "DataType"), parent, name);
    if (kid(dt, "List")) return typeName(kid(kid(dt, "List"), "DataType"), parent, name);
    if (kid(dt, "DataTypeIdentifier")) return `.${pkg}.DataType_${text(dt, "DataTypeIdentifier")}`;
    return `.${parent}.${name}_Struct`;
  };
  const message = (name, nodes, full) => ({
    name,
    nestedType: nodes.flatMap((node) => {
      const dt = kid(node, "DataType");
      const struct = kid(dt, "Structure") ?? kid(kid(kid(dt, "List"), "DataType"), "Structure");
      const n = text(node, "Identifier");
      return struct ? [message(`${n}_Struct`, kids(struct, "Element"), `${full}.${n}_Struct`)] : [];
    }),
    field: nodes.map((node, i) => {
      const dt = kid(node, "DataType");
      const n = text(node, "Identifier");
      return { name: n, jsonName: n, number: i + 1, label: isList(dt) ? REPEATED : OPTIONAL, type: MESSAGE, typeName: typeName(dt, full, n) };
    }),
  });
  const rpc = (name, input, output, serverStreaming = false) => ({ name, inputType: input, outputType: output, serverStreaming });
  const own = (name) => `.${pkg}.${name}`;

  const messageType = [];
  const method = [];
  for (const def of kids(feature, "DataTypeDefinition")) {
    const name = `DataType_${text(def, "Identifier")}`;
    messageType.push(message(name, [def], `${pkg}.${name}`));
  }
  for (const command of kids(feature, "Command")) {
    const c = text(command, "Identifier");
    const intermediate = kids(command, "IntermediateResponse");
    messageType.push(message(`${c}_Parameters`, kids(command, "Parameter"), `${pkg}.${c}_Parameters`));
    messageType.push(message(`${c}_Responses`, kids(command, "Response"), `${pkg}.${c}_Responses`));
    if (intermediate.length) messageType.push(message(`${c}_IntermediateResponses`, intermediate, `${pkg}.${c}_IntermediateResponses`));
    if (text(command, "Observable") === "No") {
      method.push(rpc(c, own(`${c}_Parameters`), own(`${c}_Responses`)));
      continue;
    }
    const uuid = SILA + "CommandExecutionUUID";
    method.push(rpc(c, own(`${c}_Parameters`), SILA + "CommandConfirmation"));
    method.push(rpc(`${c}_Info`, uuid, SILA + "ExecutionInfo", true));
    if (intermediate.length) method.push(rpc(`${c}_Intermediate`, uuid, own(`${c}_IntermediateResponses`), true));
    method.push(rpc(`${c}_Result`, uuid, own(`${c}_Responses`)));
  }
  for (const property of kids(feature, "Property")) {
    const observable = text(property, "Observable") === "Yes";
    const p = `${observable ? "Subscribe" : "Get"}_${text(property, "Identifier")}`;
    messageType.push(message(`${p}_Parameters`, [], `${pkg}.${p}_Parameters`));
    messageType.push(message(`${p}_Responses`, [property], `${pkg}.${p}_Responses`));
    method.push(rpc(p, own(`${p}_Parameters`), own(`${p}_Responses`), observable));
  }

  const file = create(FileDescriptorProtoSchema, {
    name: `sila2/${id}.proto`,
    package: pkg,
    syntax: "proto3",
    dependency: [FRAMEWORK],
    messageType,
    service: [{ name: id, method }],
  });
  const registry = createFileRegistry(file, (name) => (name === FRAMEWORK ? file_sila2_SiLAFramework : undefined));
  return registry.getService(`${pkg}.${id}`);
}
