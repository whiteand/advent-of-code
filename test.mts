import fs from "node:fs/promises";

class Vec2 {
  private x: number;
  private y: number;

  static ZERO = new Vec2(0, 0);

  constructor(x: number, y: number) {
    this.x = x;
    this.y = y;
  }

  copy(position: Vec2) {
    this.x = position.x;
    this.y = position.y;
    return this;
  }

  set(arg0: number, arg1: number) {
    this.x = arg0;
    this.y = arg1;
    return this;
  }

  isZero(): boolean {
    return (
      Math.abs(this.x) < Number.EPSILON && Math.abs(this.y) < Number.EPSILON
    );
  }

  clone() {
    return new Vec2(this.x, this.y);
  }

  add(another: Vec2) {
    this.x += another.x;
    this.y += another.y;
    return this;
  }
  sub(another: Vec2) {
    this.x -= another.x;
    this.y -= another.y;
    return this;
  }
  mul(k: number) {
    this.x *= k;
    this.y *= k;
    return this;
  }

  neg() {
    this.x = -this.x;
    this.y = -this.y;
    return this;
  }

  toString() {
    const { x, y } = this;
    return `(${x}, ${y})`;
  }

  equal(b: Vec2) {
    return this.x === b.x && this.y === b.y;
  }
}

class BaseNode {
  protected attrs: Map<string, string>;
  public readonly id: string;
  protected position: Vec2 | null;
  constructor(id: string) {
    this.id = id;
    this.attrs = new Map();
    this.position = null;
  }

  hasPosition(): boolean {
    return this.position != null;
  }

  setPosition(position: Vec2) {
    if (this.position) {
      if (!position.equal(this.position)) {
        throw new Error("unreachable");
      }
      return;
    }
    this.position = position;
  }

  setAttribute(key: string, value: string) {
    this.attrs.set(key, value);
  }

  setTemporaryAttribute(key: string, value: string) {
    const prev = this.attrs.get(key);
    const attrs = this.attrs;
    attrs.set(key, value);
    if (prev != null) {
      return {
        [Symbol.dispose]() {
          attrs.set(key, prev);
        },
      };
    } else {
      return {
        [Symbol.dispose]() {
          attrs.delete(key, prev);
        },
      };
    }
  }

  deleteAttribute(key: string) {
    this.attrs.delete(key);
  }

  getAttributesString(): string {
    return [...this.attrs].map(([k, v]) => `${k}="${v}"`).join(";");
  }

  get label() {
    return this.attrs.get("label") ?? this.id;
  }

  set label(value: string) {
    this.attrs.set("label", value);
  }
}

class GraphNode extends BaseNode {
  type = "graph" as const;
  zeros: Map<string, number>;

  constructor(id: string, position: Vec2 | null) {
    super(id);
    this.position = position;
    this.zeros = new Map();
    this.initAttrs();
  }

  initAttrs() {
    if (this.id.startsWith("b")) {
      this.label = this.position!.toString();
      this.setAttribute("style", "filled");
      this.setAttribute("fillcolor", "#1e1e1e");
      this.setAttribute("fontcolor", "#fff");
    } else if (this.position) {
      this.label = `${this.id} ${this.position.toString()}`;
      this.setAttribute("style", "filled");
      this.setAttribute("fillcolor", "#1e1e1e");
      this.setAttribute("fontcolor", "#fff");
    } else {
      this.label = this.id;
      this.setAttribute("style", "filled");
      this.setAttribute("fontcolor", "#ffffff");
    }
  }

  override setPosition(position: Vec2) {
    super.setPosition(position);
    this.label = `${this.id} (${position.toString()})`;
    this.setAttribute("style", "filled");
    this.setAttribute("fillcolor", "#1e1e1e");
    this.setAttribute("fontcolor", "#fff");
  }

  override hasPosition(): boolean {
    return this.position != null;
  }

  addZero(zeroId: string, coef: number) {
    this.zeros.set(zeroId, coef);
  }

  *neighbours() {
    for (const entry of this.zeros) {
      yield entry;
    }
  }
}

class ZeroNode extends BaseNode {
  type = "zero" as const;
  coefs: Map<string, number>;

  constructor(id: string, list: Iterable<[string, number]>) {
    super(id);
    this.position = Vec2.ZERO;
    this.coefs = new Map(list);
    this.setAttribute("label", "0");
    this.setAttribute("style", "filled");
    this.setAttribute("fillcolor", "#eaeaea");
    this.setAttribute("fontcolor", "#ffffff");
  }

  addZero() {
    throw new Error("Unreahcable");
  }

  *neighbours() {
    for (const entry of this.coefs) {
      yield entry;
    }
  }

  hasPosition(): boolean {
    return true;
  }
}

class Graph {
  private zerosCounter: number = 0;
  private biasCounter: number = 0;
  private nodes: Map<string, ZeroNode | GraphNode>;

  *nodesWithPosition() {
    for (const node of this.nodes.values()) {
      if (node.position) {
        yield node;
      }
    }
  }
  *zeros() {
    for (const node of this.nodes.values()) {
      if (node.type === "zero") {
        yield node;
      }
    }
  }

  addZero(arg0: Iterable<[string, number]>) {
    const id = `z${(this.zerosCounter += 1)}`;
    const zeroNode = new ZeroNode(id, arg0);
    for (const coef of zeroNode.coefs) {
      const node = this.getNode(coef[0]);
      node.addZero(id, coef[1]);
    }
    this.nodes.set(id, zeroNode);
    return zeroNode;
  }

  constructor() {
    this.nodes = new Map();
  }
  addNode(id: string, position: Vec2 | null) {
    const node = new GraphNode(id, position);
    this.nodes.set(id, node);
    return node;
  }

  getNode(id: string): GraphNode | ZeroNode {
    return this.nodes.get(id)!;
  }

  addBiasNode(bias: Vec2) {
    const id = `b${this.biasCounter++}`;
    const node = this.addNode(id, bias);
    return node;
  }

  static dotFromNodes(nodesIt: Iterable<GraphNode | ZeroNode>) {
    const nodes = [...nodesIt];
    const res = [];
    res.push(`digraph {`);
    for (const node of nodes) {
      res.push(`  ${node.id} [${node.getAttributesString()}]`);
    }
    for (const node of nodes) {
      if (node.type === "graph") {
        for (const [zeros, value] of node.zeros.entries()) {
          if (!nodes.some((x) => x.id === zeros)) continue;
          res.push(`${zeros} -> ${node.id} [label="${value}"; minlen="2"]`);
        }
      }
    }
    // 0 [ label = "DVSB" label="DVSB"]
    res.push(`}`);

    return res.join("\n");
  }
  toDot() {
    return Graph.dotFromNodes(this.nodes.values());
  }
}

type Relation =
  | {
      type: "at";
      id: string;
      coords: Vec2;
    }
  | {
      type: "between";
      middle: string;
      left: string;
      right: string;
    }
  | {
      type: "from";
      source: string;
      destination: string;
      distance: Vec2;
    };

function parseRelation(line: string): Relation {
  let [id, input] = line.split(" is ");
  id = id.trim();
  if (input.startsWith("between")) {
    input = input.replace(/^between\s+/, "");
    let [left, right] = input.split(" and ");
    left = left.trim();
    right = right.trim();
    return {
      type: "between" as const,
      middle: id,
      left: left,
      right: right,
    };
  }
  if (input.startsWith("at")) {
    input = input.replace(/^at\s+/, "");
    const coords = parseCoords(input);
    return {
      type: "at" as const,
      id,
      coords,
    };
  }
  if (input.includes(" from ")) {
    let [coordsString, right] = input.split(" from ");
    const coords = parseCoords(coordsString);
    right = right.trim();
    return {
      type: "from" as const,
      source: right,
      destination: id,
      distance: coords,
    };
  }
  console.log([input]);
  throw new Error("not implemented");
}

function parseCoords(coords: string): Vec2 {
  const [x, y] = coords
    .split(",")
    .map((coord) => Number.parseInt(coord.trim(), 10));

  return new Vec2(x, y);
}

function getRelationNodeIds(relation: Relation): string[] {
  if (relation.type === "at") {
    return [relation.id];
  }
  if (relation.type === "between") {
    return [relation.left, relation.right, relation.middle];
  }
  if (relation.type === "from") {
    return [relation.source, relation.destination];
  }
  throw new Error("Unreachable");
}

async function main() {
  const x = await fs.readFile("./y26/d07/input.txt", "utf-8");

  const lines: string[] = x.trim().split("\n");

  const relations = lines.map((line) => parseRelation(line));

  const nodeIds = [...new Set(relations.flatMap(getRelationNodeIds))];

  const graph = new Graph();

  for (const nodeId of nodeIds) {
    graph.addNode(nodeId);
  }

  for (const relation of relations) {
    if (relation.type === "at") {
      const node = graph.getNode(relation.id)!;
      node.setPosition(relation.coords);
      continue;
    }
    if (relation.type === "between") {
      graph.addZero([
        [relation.middle, 2],
        [relation.left, -1],
        [relation.right, -1],
      ]);
    }
    if (relation.type === "from") {
      let nodes: [string, number][] = [];
      if (!relation.distance.isZero()) {
        const biasNode = graph.addBiasNode(relation.distance);
        nodes.push([biasNode.id, 1]);
      }
      // source + bias - destination=
      nodes.push([relation.source, 1]);
      nodes.push([relation.destination, -1]);
      graph.addZero(nodes);
    }
  }

  while (true) {
    let updates = 0;
    updates += collapseTrivial(graph);
    if (updates === 0) {
      break;
    }
  }

  console.log(`Part 1: ${graph.getNode("SHOVEL").position!}`);

  const pos = resolvePosition(graph, "X");

  fs.writeFile("./graph2.dot", graph.toDot());
}

function* combinationIndexes(
  len: number,
  select: number,
): Generator<number[], void, unknown> {
  if (select === 0) {
    return;
  }
  if (select === 1) {
    for (let i = 0; i < len; i++) {
      yield [i];
    }
    return;
  }
  let first = 0;
  for (const rest of combinationIndexes(len - 1, select - 1)) {
    yield [first, ...rest.map((x) => x + 1)];
  }
  for (const rest of combinationIndexes(len - 1, select)) {
    yield rest.map((x) => x + 1);
  }
}
function* combinations<T>(a: T[], select: number) {
  for (const indexes of combinationIndexes(a.length, select)) {
    yield indexes.map((i) => a[i]);
  }
}

function getAllButOneEntrySubgraphs(
  graph: Graph,
): [subgraph: Set<string>, zero: ZeroNode, excluded: string][] {
  const zeros = [...graph.zeros()];
  const res: [subgraph: Set<string>, zero: ZeroNode, excluded: string][] = [];

  for (const zero of zeros) {
    const coefs = [...zero.coefs.entries()];
    for (let i = 0; i < coefs.length; i++) {
      const excludedId = coefs[i][0];
      const subgraph = takeSubgraph(graph, zero, excludedId);
      if (subgraph) {
        res.push([subgraph, zero, excludedId]);
      }
    }
  }

  return res;
}

const BREAK = Symbol("break");
const CONTINUE = Symbol("continue");
const SKIP_CHILDREN = Symbol("skip-children");

function* bfs<T>(
  start: T,
  getNext: (value: T) => Iterable<T>,
): Generator<[T, number], void, typeof BREAK | typeof CONTINUE | unknown> {
  const visited = new Set<T>();

  const toVisit: [T, number][] = [[start, 0]];
  while (toVisit.length > 0) {
    const entry = toVisit.shift()!;
    const element = entry[0];
    const steps = entry[1];
    if (visited.has(entry[0])) {
      continue;
    }
    const command = yield entry;
    visited.add(entry[0]);
    if (command === BREAK) {
      break;
    }
    if (command === CONTINUE) {
      continue;
    }
    const nextElements = getNext(element);
    for (const child of nextElements) {
      if (visited.has(child)) continue;
      toVisit.push([child, steps + 1]);
    }
  }
}

function takeSubgraph(
  graph: Graph,
  zero: ZeroNode,
  excludedId: string,
): Set<string> | null {
  const visited = new Set<string>();
  const getNext = (node: ZeroNode | GraphNode) => {
    const nextNodes = [...node.neighbours()].map((x) => graph.getNode(x[0]));

    if (node.id == zero.id) {
      // We should not iterate into excluded node
      const ind = nextNodes.findIndex((x) => x.id === excludedId);
      if (ind < 0) throw new Error();
      nextNodes.splice(ind, 1);
    }
    return nextNodes;
  };
  const it = bfs(zero, getNext);
  let nextCommand = undefined;
  while (true) {
    const entry = it.next(nextCommand);
    nextCommand = undefined;
    if (entry.done) break;
    const node = entry.value[0];
    visited.add(node.id);
    if (node.id === excludedId) {
      return null;
    }
  }
  return visited;
}

function collapseTrivial(graph: Graph) {
  const zeros = [...graph.zeros()];
  let updated = true;
  let totalKnown = Vec2.ZERO.clone();
  let updates = 0;
  const scratch = new Vec2(0, 0);
  while (updated && zeros.length > 0) {
    updated = false;
    zero: for (let i = 0; i < zeros.length; i++) {
      totalKnown.set(0, 0);
      const zero = zeros[i];
      let unknownCounter = 0;
      let unknownEntry: [string, number] | null = null;
      for (const entry of zero.coefs) {
        const [n, c] = entry;
        const node = graph.getNode(n);
        if (!node.position) {
          unknownCounter += 1;
          if (unknownCounter > 1) {
            continue zero;
          } else {
            unknownEntry = entry;
          }
        } else {
          scratch.copy(node.position).mul(c);
          totalKnown.add(scratch);
        }
      }
      if (!unknownEntry) {
        continue;
      }
      const unknownNodeId = unknownEntry[0];
      const unknownNodeCoef = unknownEntry[1];
      const unknownNode = graph.getNode(unknownNodeId);
      if (unknownNode.type !== "graph") throw new Error("");

      updated = true;

      updates += 1;
      unknownNode.setPosition(
        scratch
          .copy(totalKnown)
          .mul(-1 / unknownNodeCoef)
          .clone(),
      );
    }
  }

  return updates;
}

function resolvePosition(graph: Graph, id: string) {
  const subgraphs = getAllButOneEntrySubgraphs(graph);

  subgraphs.sort((a, b) => b[0].size - a[0].size);

  while (subgraphs.length > 0) {
    const [subgraph, zeroNode, excludedId] = subgraphs.pop()!;
    using _style = zeroNode.setTemporaryAttribute("fillcolor", "yellow");
    using _style2 = zeroNode.setTemporaryAttribute("fontcolor", "black");
    const excludedNode = graph.getNode(excludedId);
    if (excludedNode.type !== "graph") throw new Error();
    if (excludedNode.hasPosition()) continue;

    const subgraphNodes = [...subgraph.values()].map((x) => graph.getNode(x));

    const unknowns = subgraphNodes.filter((x) => !x.hasPosition());

    const knowns = subgraphNodes.filter((x) => x.hasPosition());
    const zeros = knowns.filter((x) => x.type === "zero");

    if (zeros.length < unknowns.length + 1) {
      continue;
    }

    console.log({ zeroNode, zeros, unknowns, subgraphNodes, excludedNode });
    excludedNode.setAttribute(`fillcolor`, "#f00");
    excludedNode.setAttribute(`fontcolor`, "#fff");
    console.log(Graph.dotFromNodes([...subgraphNodes, excludedNode]));
    console.log(`Searching for ${excludedId} using zero: ${zeroNode.id}`);

    const lefts: Map<string, number>[] = [];
    for (const zero of zeros) {
      const left = new Map<string, number>();

      for (const [n, c] of zero.neighbours()) {
        left.set(n, c);
      }

      lefts.push(left);
    }

    const solution = solve(lefts, excludedId);

    throw new Error();

    // const result = calculateSum(graph, sum);
    // if (result.remainder.size === 0) {
    //   excludedNode.position = result.known;
    //   continue;
    // }
  }

  console.log(subgraphs);
}

function isZero(v: number) {
  return Math.abs(v) < Number.EPSILON;
}

function addToSum(sum: Map<string, number>, id: string, value: number) {
  const prev = sum.get(id) ?? 0;
  const newValue = value + prev;
  if (isZero(newValue)) {
    sum.delete(id);
  } else {
    sum.set(id, newValue);
  }
}

await main();
