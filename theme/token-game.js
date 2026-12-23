// Purpose: let a reader play the nets in the book by clicking transitions.
// Responsibilities: draw tokens, fire enabled transitions, and say why a
// blocked one is blocked, in the words `heaven` uses.
// Rationale: a teaching toy, not the kernel. It follows the same firing rule
// (src/semantics.rs), but only `heaven check` explores every path.
(() => {
  "use strict";
  const SVG = "http://www.w3.org/2000/svg";
  const CEILING = 8;

  const count = (game, place) => game.marking[place] || 0;
  const capacity = (game, place) => game.net.place[place]?.capacity ?? CEILING;
  const inputs = (t) => t.in || [];
  const outputs = (t) => t.out || [];

  function blocker(game, name) {
    const t = game.net.transition[name];
    const empty = inputs(t).filter((p) => count(game, p) === 0);
    if (empty.length > 0) return `no token in ${empty.join(", ")}`;
    const full = outputs(t).filter(
      (p) => !inputs(t).includes(p) && count(game, p) >= capacity(game, p),
    );
    return full.length > 0 ? `${full.join(", ")} is full` : null;
  }

  function skippedGate(game, t) {
    return outputs(t).find((p) => {
      const prior = game.net.place[p]?.gate?.requires_prior;
      return prior && !game.seen.has(prior);
    });
  }

  function move(game, t, succeeds) {
    for (const p of inputs(t)) game.marking[p] -= 1;
    if (!succeeds) return;
    for (const p of outputs(t)) {
      game.marking[p] = count(game, p) + 1;
      game.seen.add(p);
    }
  }

  function verdict(game) {
    const finished = game.net.terminal.find((p) => count(game, p) > 0);
    if (finished) return ` ${finished} holds a token, so the process may stop here.`;
    const names = Object.keys(game.net.transition);
    const stuck = names.every((name) => blocker(game, name));
    return stuck ? " Nothing can fire and nothing is finished: a deadlock." : "";
  }

  function fire(game, name) {
    const reason = blocker(game, name);
    if (reason) return say(game, `${name} is not enabled (${reason}).`, true);
    const t = game.net.transition[name];
    const gated = skippedGate(game, t);
    const succeeds = t.kind !== "prob" || Math.random() < t.p;
    move(game, t, succeeds);
    draw(game);
    if (gated && succeeds) {
      const prior = game.net.place[gated].gate.requires_prior;
      return say(game, `Gate violation: ${name} reached ${gated} without ${prior}.`, true);
    }
    const what = succeeds ? "fired" : "failed and burned its token";
    return say(game, `${name} ${what}.${verdict(game)}`, false);
  }

  function say(game, text, bad) {
    game.status.textContent = text;
    game.status.classList.toggle("bad", bad);
  }

  function tokens(node, amount) {
    node.querySelectorAll(".token").forEach((dot) => dot.remove());
    const circle = node.querySelector("ellipse");
    const x = Number(circle.getAttribute("cx")) - ((amount - 1) * 11) / 2;
    const y = Number(circle.getAttribute("cy")) + 15;
    for (let i = 0; i < amount; i += 1) {
      const dot = document.createElementNS(SVG, "circle");
      dot.setAttribute("class", "token");
      dot.setAttribute("cx", x + i * 11);
      dot.setAttribute("cy", y);
      dot.setAttribute("r", 4.5);
      node.append(dot);
    }
  }

  function draw(game) {
    for (const [name, node] of game.nodes) {
      if (name in game.net.transition) {
        const enabled = !blocker(game, name);
        node.classList.toggle("enabled", enabled);
        node.setAttribute("aria-disabled", String(!enabled));
      } else {
        tokens(node, count(game, name));
      }
    }
  }

  function reset(game) {
    game.marking = { ...game.net.initial };
    game.seen = new Set(Object.keys(game.marking).filter((p) => count(game, p) > 0));
    draw(game);
    say(game, "Click a box to fire it. Highlighted boxes are enabled.", false);
  }

  function makeButton(game, name, node) {
    node.setAttribute("role", "button");
    node.setAttribute("tabindex", "0");
    node.setAttribute("aria-label", `Fire ${name}`);
    node.addEventListener("click", () => fire(game, name));
    node.addEventListener("keydown", (event) => {
      if (event.key !== "Enter" && event.key !== " ") return;
      event.preventDefault();
      fire(game, name);
    });
  }

  function panel(figure, game) {
    const bar = document.createElement("div");
    bar.className = "net-panel";
    game.status = document.createElement("span");
    game.status.setAttribute("role", "status");
    const again = document.createElement("button");
    again.type = "button";
    again.textContent = "Reset";
    again.addEventListener("click", () => reset(game));
    bar.append(game.status, again);
    figure.append(bar);
  }

  function start(figure) {
    const game = { net: JSON.parse(figure.dataset.net), nodes: new Map() };
    for (const node of figure.querySelectorAll("g.node")) {
      const name = node.querySelector("title").textContent;
      game.nodes.set(name, node);
      if (name in game.net.transition) makeButton(game, name, node);
    }
    panel(figure, game);
    reset(game);
  }

  document.querySelectorAll("figure.net[data-net]").forEach(start);
})();
