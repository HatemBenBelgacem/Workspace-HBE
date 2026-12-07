// Brücke zwischen der Leptos-Oberfläche und dem BPMN-2.0-Editor bpmn-js (https://bpmn.io).
//
// Die Bibliothek (bpmn-js mit Token-Simulation) liegt als eigenes Bundle unter /vendor/bpmn/
// (gebaut in tools/bpmn-bundle) und wird erst geladen, wenn ein Editor geöffnet wird.
// Rust ruft die Funktionen unter `window.hbeBpmn` auf (siehe src/components/bpmn/components/editor_js.rs).
(function () {
  "use strict";

  var BASE = "/vendor/bpmn/";

  // Deutsche Texte für Palette, Kontextmenü und Elementauswahl.
  var GERMAN = {
    "Activate hand tool": "Hand-Werkzeug (verschieben)",
    "Activate lasso tool": "Lasso-Werkzeug (auswählen)",
    "Activate create/remove space tool": "Platz schaffen oder entfernen",
    "Activate global connect tool": "Verbindungs-Werkzeug",
    "Create start event": "Startereignis anlegen",
    "Create intermediate/boundary event": "Zwischenereignis anlegen",
    "Create end event": "Endereignis anlegen",
    "Create gateway": "Gateway anlegen",
    "Create task": "Aufgabe anlegen",
    "Create data object reference": "Datenobjekt anlegen",
    "Create data store reference": "Datenspeicher anlegen",
    "Create expanded sub-process": "Aufgeklappten Teilprozess anlegen",
    "Create pool/participant": "Pool/Teilnehmer anlegen (horizontal)",
    "Create group": "Gruppe anlegen",
    "Append end event": "Endereignis anhängen",
    "Append gateway": "Gateway anhängen",
    "Append task": "Aufgabe anhängen",
    "Append intermediate/boundary event": "Zwischenereignis anhängen",
    "Append receive task": "Empfangsaufgabe anhängen",
    "Append message intermediate catch event": "Nachrichten-Zwischenereignis anhängen",
    "Append timer intermediate catch event": "Zeitgeber-Zwischenereignis anhängen",
    "Append conditional intermediate catch event": "Bedingungs-Zwischenereignis anhängen",
    "Append signal intermediate catch event": "Signal-Zwischenereignis anhängen",
    "Append compensation activity": "Kompensationsaktivität anhängen",
    "Add text annotation": "Kommentar als Textanmerkung anhängen",
    "Add lane above": "Bahn davor hinzufügen (oben bzw. links)",
    "Add lane below": "Bahn danach hinzufügen (unten bzw. rechts)",
    "Divide into two lanes": "In zwei Bahnen teilen",
    "Divide into three lanes": "In drei Bahnen teilen",
    "Change element": "Element ändern",
    "Change type": "Typ ändern",
    "Connect to other element": "Mit anderem Element verbinden",
    "Connect using association": "Mit Assoziation verbinden",
    "Connect using data input association": "Mit Dateneingabe verbinden",
    "Delete": "Löschen",
    "Align elements": "Elemente ausrichten",
    "Distribute elements horizontally": "Horizontal verteilen",
    "Distribute elements vertically": "Vertikal verteilen",
    "Search in diagram": "Im Diagramm suchen",
    "Open {element}": "{element} öffnen",
    "Toggle non-interrupting": "Nicht unterbrechend umschalten",
    "Loop": "Schleife",
    "Parallel multi-instance": "Mehrfach parallel",
    "Sequential multi-instance": "Mehrfach sequenziell",
    "Collection": "Sammlung",
    "Participant multiplicity": "Mehrere Teilnehmer",
    "Task": "Aufgabe",
    "User task": "Benutzeraufgabe",
    "Manual task": "Manuelle Aufgabe",
    "Service task": "Serviceaufgabe",
    "Script task": "Skriptaufgabe",
    "Business rule task": "Geschäftsregelaufgabe",
    "Send task": "Sendeaufgabe",
    "Receive task": "Empfangsaufgabe",
    "Call activity": "Aufruf-Aktivität",
    "Sub-process (collapsed)": "Teilprozess (zugeklappt)",
    "Sub-process (expanded)": "Teilprozess (aufgeklappt)",
    "Event sub-process": "Ereignis-Teilprozess",
    "Transaction": "Transaktion",
    "Ad-hoc sub-process": "Ad-hoc-Teilprozess",
    "Exclusive gateway": "Exklusives Gateway",
    "Parallel gateway": "Paralleles Gateway",
    "Inclusive gateway": "Inklusives Gateway",
    "Complex gateway": "Komplexes Gateway",
    "Event-based gateway": "Ereignisbasiertes Gateway",
    "Start event": "Startereignis",
    "End event": "Endereignis",
    "Intermediate throw event": "Auslösendes Zwischenereignis",
    "Message start event": "Nachrichten-Startereignis",
    "Timer start event": "Zeitgeber-Startereignis",
    "Conditional start event": "Bedingungs-Startereignis",
    "Signal start event": "Signal-Startereignis",
    "Message end event": "Nachrichten-Endereignis",
    "Escalation end event": "Eskalations-Endereignis",
    "Error end event": "Fehler-Endereignis",
    "Compensation end event": "Kompensations-Endereignis",
    "Signal end event": "Signal-Endereignis",
    "Terminate end event": "Terminierungs-Endereignis",
    "Message intermediate catch event": "Nachrichten-Zwischenereignis (eintretend)",
    "Message intermediate throw event": "Nachrichten-Zwischenereignis (auslösend)",
    "Timer intermediate catch event": "Zeitgeber-Zwischenereignis",
    "Escalation intermediate throw event": "Eskalations-Zwischenereignis",
    "Conditional intermediate catch event": "Bedingungs-Zwischenereignis",
    "Link intermediate catch event": "Link-Zwischenereignis (eintretend)",
    "Link intermediate throw event": "Link-Zwischenereignis (auslösend)",
    "Compensation intermediate throw event": "Kompensations-Zwischenereignis",
    "Signal intermediate catch event": "Signal-Zwischenereignis (eintretend)",
    "Signal intermediate throw event": "Signal-Zwischenereignis (auslösend)",
    "Sequence flow": "Sequenzfluss",
    "Default flow": "Standardfluss",
    "Conditional flow": "Bedingter Fluss",
    "Data object reference": "Datenobjekt",
    "Data store reference": "Datenspeicher",
    "Expanded pool/participant": "Aufgeklappter Pool",
    "Empty pool/participant": "Leerer Pool",
    "Tasks": "Aufgaben",
    "Gateways": "Gateways",
    "Events": "Ereignisse",
    "Sub-processes": "Teilprozesse",
    "Data objects": "Datenobjekte",
    "Participants": "Teilnehmer",
    // Bezeichnungen im Kommentar-Fenster für Elemente ohne Namen
    "Participant": "Pool",
    "Lane": "Bahn",
    "Group": "Gruppe",
    "Sub process": "Teilprozess",
    "Message flow": "Nachrichtenfluss",
    "Association": "Assoziation",
    "Intermediate catch event": "Eintretendes Zwischenereignis",
    "Boundary event": "Randereignis",
    // Token-Simulation
    "Token Simulation": "Token-Simulation",
    "Play Simulation": "Simulation fortsetzen",
    "Pause Simulation": "Simulation anhalten",
    "Play/Pause Simulation": "Simulation fortsetzen/anhalten",
    "Reset Simulation": "Simulation zurücksetzen",
    "Toggle Simulation Log": "Protokoll ein-/ausblenden",
    "Simulation Log": "Simulationsprotokoll",
    "Set animation speed = {speed}": "Geschwindigkeit {speed}",
    "Set Sequence Flow": "Ausgehenden Fluss wählen",
    "Trigger Event": "Ereignis auslösen",
    "Focus process instance {scopeId}": "Prozessinstanz {scopeId} hervorheben",
    "Found unsupported elements": "Nicht unterstützte Elemente gefunden",
    "Not supported": "Nicht unterstützt",
    "No Entries": "Keine Einträge",
    "Close": "Schliessen",
    "Finished": "Beendet",
    "{name} started": "{name} gestartet",
    "{name} finished": "{name} beendet",
    "{name} canceled": "{name} abgebrochen",
    "Process started": "Prozess gestartet",
    "Process finished": "Prozess beendet",
    "Process canceled": "Prozess abgebrochen",
    "SubProcess started": "Teilprozess gestartet",
    "SubProcess finished": "Teilprozess beendet",
    "SubProcess canceled": "Teilprozess abgebrochen",
    "Slow": "langsam",
    "Normal": "normal",
    "Fast": "schnell",
    "Start Event": "Startereignis",
    "End Event": "Endereignis",
    "Boundary Event": "Randereignis",
    "Intermediate Event": "Zwischenereignis",
    "Exclusive Gateway": "Exklusives Gateway",
    "Inclusive Gateway": "Inklusives Gateway",
    "Parallel Gateway": "Paralleles Gateway",
    "User Task": "Benutzeraufgabe",
    "Manual Task": "Manuelle Aufgabe",
    "Service Task": "Serviceaufgabe",
    "Script Task": "Skriptaufgabe",
    "Business Rule Task": "Geschäftsregelaufgabe",
    "Send Task": "Sendeaufgabe",
    "Receive Task": "Empfangsaufgabe",
    "Call Activity": "Aufruf-Aktivität",
  };

  function translate(template, replacements) {
    replacements = replacements || {};
    var text = GERMAN[template] || template;
    return text.replace(/{([^}]+)}/g, function (_, key) {
      return replacements[key] !== undefined ? replacements[key] : "{" + key + "}";
    });
  }

  // ---------------------------------------------------------------------------------------------
  // Ausrichtung von Pools und Bahnen (Swimlanes)
  //
  // bpmn-js kann horizontale und vertikale Pools darstellen (Attribut `isHorizontal` im BPMN-DI),
  // bietet in der Palette aber nur horizontale an. Dieses Modul ergänzt:
  //  - einen Palette-Eintrag für vertikale Pools,
  //  - einen Eintrag im Kontextmenü von Pool und Bahn, der die Ausrichtung umschaltet.
  // Beim Umschalten wird der ganze Pool an seiner linken oberen Ecke gespiegelt (x und y vertauscht):
  // Bahnen liegen danach neben- statt untereinander, der Ablauf geht von oben nach unten statt von
  // links nach rechts. Die Umschaltung ist ein Befehl im Verlauf und lässt sich rückgängig machen.
  // ---------------------------------------------------------------------------------------------

  var TOGGLE_COMMAND = "hbe.participant.toggleOrientation";

  function isType(element, type) {
    var bo = element && element.businessObject;
    return !!(bo && bo.$instanceOf && bo.$instanceOf(type));
  }

  function isHorizontal(element) {
    var di = element && element.di;
    return !di || di.isHorizontal === undefined || di.isHorizontal === null ? true : !!di.isHorizontal;
  }

  function isLabel(element) {
    return !!(element && element.labelTarget);
  }

  function isConnection(element) {
    return !!(element && element.waypoints);
  }

  function participantOf(element) {
    var e = element;
    while (e && !isType(e, "bpmn:Participant")) e = e.parent;
    return e || null;
  }

  // Elemente, deren Rahmen mitgespiegelt wird (Breite und Höhe tauschen).
  function isContainer(element) {
    if (isType(element, "bpmn:Participant") || isType(element, "bpmn:Lane") || isType(element, "bpmn:Group")) return true;
    return isType(element, "bpmn:SubProcess") && element.di && element.di.isExpanded === true;
  }

  // Alle Elemente im Pool (rekursiv), inklusive Beschriftungen.
  function collect(participant) {
    var seen = new Set();
    var list = [];
    function add(e) {
      if (!e || seen.has(e)) return;
      seen.add(e);
      list.push(e);
      (e.labels || []).forEach(add);
      (e.children || []).forEach(add);
      (e.attachers || []).forEach(add);
    }
    add(participant);
    return list;
  }

  function bounds(e) {
    return { x: e.x, y: e.y, width: e.width, height: e.height };
  }

  function center(b) {
    return { x: b.x + b.width / 2, y: b.y + b.height / 2 };
  }

  function OrientationHandler(bpmnFactory, modeling) {
    this._bpmnFactory = bpmnFactory;
    this._modeling = modeling;
  }
  OrientationHandler.$inject = ["bpmnFactory", "modeling"];

  OrientationHandler.prototype._setShapeBounds = function (shape, b) {
    shape.x = b.x;
    shape.y = b.y;
    shape.width = b.width;
    shape.height = b.height;
    var di = shape.di;
    if (!di) return;
    var target = di;
    if (isLabel(shape)) {
      if (!di.label) di.label = this._bpmnFactory.create("bpmndi:BPMNLabel");
      target = di.label;
    }
    if (!target.bounds) target.bounds = this._bpmnFactory.create("dc:Bounds");
    target.bounds.set("x", b.x);
    target.bounds.set("y", b.y);
    target.bounds.set("width", b.width);
    target.bounds.set("height", b.height);
  };

  OrientationHandler.prototype._setWaypoints = function (connection, waypoints) {
    connection.waypoints = waypoints;
    if (connection.di) connection.di.set("waypoint", this._bpmnFactory.createDiWaypoints(waypoints));
  };

  OrientationHandler.prototype._apply = function (state) {
    var self = this;
    state.shapes.forEach(function (s) { self._setShapeBounds(s.element, s.bounds); });
    state.connections.forEach(function (c) { self._setWaypoints(c.element, c.waypoints); });
    state.orientation.forEach(function (o) { o.element.di.set("isHorizontal", o.horizontal); });
  };

  OrientationHandler.prototype.execute = function (context) {
    var participant = context.participant;
    var elements = collect(participant);
    var ox = participant.x;
    var oy = participant.y;
    function transpose(p) { return { x: ox + (p.y - oy), y: oy + (p.x - ox) }; }

    var oldState = { shapes: [], connections: [], orientation: [] };
    var newState = { shapes: [], connections: [], orientation: [] };
    var newBounds = new Map();

    function moveTo(e, c) {
      return { x: c.x - e.width / 2, y: c.y - e.height / 2, width: e.width, height: e.height };
    }

    // 1. Behälter und gewöhnliche Elemente (ohne Randereignisse und Beschriftungen)
    elements.forEach(function (e) {
      if (isConnection(e) || isLabel(e) || e.host) return;
      var b;
      if (isContainer(e)) {
        var p = transpose(e);
        b = { x: p.x, y: p.y, width: e.height, height: e.width };
      } else {
        b = moveTo(e, transpose(center(e)));
      }
      newBounds.set(e, b);
    });

    // 2. Randereignisse bleiben auf derselben (gespiegelten) Seite ihres Wirts.
    elements.forEach(function (e) {
      if (!e.host || isLabel(e)) return;
      var host = e.host;
      var nb = newBounds.get(host) || bounds(host);
      var hc = center(host);
      var c = center(e);
      var hw = host.width / 2, hh = host.height / 2;
      var nc = center(nb);
      var dx = c.x - hc.x, dy = c.y - hc.y;
      newBounds.set(e, moveTo(e, { x: nc.x + (dy / hh) * (nb.width / 2), y: nc.y + (dx / hw) * (nb.height / 2) }));
    });

    // 3. Beschriftungen wandern mit ihrem Element mit.
    elements.forEach(function (e) {
      if (!isLabel(e)) return;
      var target = e.labelTarget;
      var delta;
      if (isConnection(target)) {
        var mid = center(e);
        var t = transpose(mid);
        delta = { x: t.x - mid.x, y: t.y - mid.y };
      } else {
        var oldC = center(target);
        var newC = center(newBounds.get(target) || bounds(target));
        delta = { x: newC.x - oldC.x, y: newC.y - oldC.y };
      }
      newBounds.set(e, { x: e.x + delta.x, y: e.y + delta.y, width: e.width, height: e.height });
    });

    newBounds.forEach(function (b, e) {
      oldState.shapes.push({ element: e, bounds: bounds(e) });
      newState.shapes.push({ element: e, bounds: b });
    });

    elements.forEach(function (e) {
      if (!isConnection(e)) return;
      oldState.connections.push({ element: e, waypoints: e.waypoints });
      newState.connections.push({
        element: e,
        waypoints: e.waypoints.map(function (p) {
          var t = transpose(p);
          if (p.original) t.original = transpose(p.original);
          return t;
        }),
      });
    });

    var horizontal = isHorizontal(participant);
    elements.forEach(function (e) {
      if (!isType(e, "bpmn:Participant") && !isType(e, "bpmn:Lane")) return;
      if (isLabel(e) || !e.di) return;
      oldState.orientation.push({ element: e, horizontal: e.di.isHorizontal });
      newState.orientation.push({ element: e, horizontal: !horizontal });
    });

    context.oldState = oldState;
    context.elements = elements;
    this._apply(newState);
    return elements;
  };

  OrientationHandler.prototype.revert = function (context) {
    this._apply(context.oldState);
    return context.elements;
  };

  // Verbindungen neu führen, damit sie zur neuen Ausrichtung passen
  // (auch Nachrichtenflüsse von und zu anderen Pools).
  OrientationHandler.prototype.postExecute = function (context) {
    var modeling = this._modeling;
    var inside = new Set(context.elements);
    var connections = new Set();
    context.elements.forEach(function (e) {
      if (isConnection(e)) connections.add(e);
      (e.incoming || []).concat(e.outgoing || []).forEach(function (c) {
        if (!inside.has(c)) connections.add(c);
      });
    });
    function dock(element, point) {
      // Ende am gespiegelten Element: in der Mitte andocken; Ende ausserhalb: Andockpunkt behalten.
      if (inside.has(element) || !point) return center(element);
      return point.original || { x: point.x, y: point.y };
    }
    connections.forEach(function (c) {
      if (!c.source || !c.target) return;
      if (inside.has(c)) {
        modeling.layoutConnection(c);
      } else {
        modeling.layoutConnection(c, {
          connectionStart: dock(c.source, c.waypoints[0]),
          connectionEnd: dock(c.target, c.waypoints[c.waypoints.length - 1]),
        });
      }
    });
  };

  function OrientationTools(commandStack, contextPad, palette, create, elementFactory, translate) {
    commandStack.registerHandler(TOGGLE_COMMAND, OrientationHandler);

    contextPad.registerProvider(this);
    palette.registerProvider(this);

    this.getContextPadEntries = function (element) {
      var participant = participantOf(element);
      if (!participant || isLabel(element)) return {};
      if (!isType(element, "bpmn:Participant") && !isType(element, "bpmn:Lane")) return {};
      var horizontal = isHorizontal(participant);
      return {
        "hbe-toggle-orientation": {
          group: "edit",
          className: "bpmn-icon-participant" + (horizontal ? " hbe-icon-vertical" : ""),
          title: horizontal ? "Pool vertikal ausrichten" : "Pool horizontal ausrichten",
          action: {
            click: function () {
              commandStack.execute(TOGGLE_COMMAND, { participant: participant });
            },
          },
        },
      };
    };

    this.getPaletteEntries = function () {
      function start(event) {
        create.start(event, elementFactory.createParticipantShape({ isExpanded: true, isHorizontal: false }));
      }
      return {
        "hbe-create-vertical-participant": {
          group: "collaboration",
          className: "bpmn-icon-participant hbe-icon-vertical",
          title: translate("Pool/Teilnehmer anlegen (vertikal)"),
          action: { dragstart: start, click: start },
        },
      };
    };
  }
  OrientationTools.$inject = ["commandStack", "contextPad", "palette", "create", "elementFactory", "translate"];

  var OrientationModule = {
    __init__: ["hbeOrientationTools"],
    hbeOrientationTools: ["type", OrientationTools],
  };

  // ---------------------------------------------------------------------------------------------
  // Kommentare
  //
  // Drei Arten:
  //  - Freier Text: Kommentar ohne Rahmen, frei auf der Zeichenfläche platziert (Palette).
  //    Technisch eine bpmn:TextAnnotation mit dem Attribut hbe:freierText="true"; bpmn-js zeichnet
  //    sie hier ohne die eckige Klammer. Andere BPMN-Werkzeuge zeigen sie als normale Textanmerkung.
  //  - Textanmerkung (bpmn:TextAnnotation): über das Kontextmenü eines Elements, mit Assoziation verbunden.
  //  - Hinterlegter Kommentar an einem Element: steht im Element als <bpmn:documentation> und wird
  //    mit einem Sprechblasen-Symbol am Element angezeigt. Bearbeitet wird er im Modalfenster der
  //    Leptos-Seite (Kontextmenü-Eintrag oder Klick auf das Symbol). Rückgängig machbar.
  // ---------------------------------------------------------------------------------------------

  var COMMENT_OVERLAY = "hbe-kommentar";
  var HBE_NS = "https://workspace-hbe/bpmn";
  var FREE_TEXT_ATTR = "hbe:freierText";

  function isFreeText(element) {
    var bo = element && element.businessObject;
    return !!(bo && isType(element, "bpmn:TextAnnotation") && bo.$attrs && String(bo.$attrs[FREE_TEXT_ATTR]) === "true");
  }

  function commentOf(element) {
    var bo = element && element.businessObject;
    var docs = (bo && bo.documentation) || [];
    return docs.length && docs[0].text ? String(docs[0].text) : "";
  }

  function canComment(element) {
    if (!element || isLabel(element) || !element.businessObject || !element.parent) return false;
    return !isType(element, "bpmn:TextAnnotation") && !isType(element, "bpmn:Process") && !isType(element, "bpmn:Collaboration");
  }

  function elementLabel(element) {
    var bo = element.businessObject;
    var name = bo && bo.name ? String(bo.name).trim() : "";
    if (name) return name;
    var type = (bo && bo.$type ? bo.$type : element.type || "").replace(/^bpmn:/, "");
    return translate(type.replace(/([a-z])([A-Z])/g, "$1 $2").replace(/^(.)(.*)$/, function (_, a, b) {
      return a + b.toLowerCase();
    }));
  }

  function Comments(
    eventBus, overlays, elementRegistry, contextPad, palette, create, elementFactory, modeling, bpmnFactory, bpmnRenderer, bpmnjs
  ) {
    var self = this;

    // Freien Text wie eine Textanmerkung zeichnen, aber ohne die eckige Klammer.
    // Ohne Text zeigt ein zarter gestrichelter Rahmen, wo das Feld liegt.
    eventBus.on("render.shape", 1500, function (event, context) {
      var element = context.element;
      if (!isFreeText(element)) return;
      var visual = bpmnRenderer.drawShape(context.gfx, element, context.attrs);
      Array.prototype.slice.call(context.gfx.querySelectorAll("path")).forEach(function (path) { path.remove(); });
      if (!String(element.businessObject.text || "").trim()) {
        var hint = svg("rect", {
          x: 0, y: 0, width: element.width, height: element.height,
          fill: "none", stroke: "#b8c0cc", "stroke-dasharray": "4 3", "class": "hbe-freitext-leer",
        });
        context.gfx.appendChild(hint);
      }
      return visual;
    });
    // Wird von hbeBpmn.mount gesetzt: Öffnet das Modalfenster (id, Bezeichnung, Text).
    this.onEdit = null;
    this.readOnly = false;

    function open(element) {
      if (self.readOnly || !self.onEdit) return;
      self.onEdit(element.id, elementLabel(element), commentOf(element));
    }

    function render(element) {
      overlays.remove({ element: element, type: COMMENT_OVERLAY });
      var text = canComment(element) ? commentOf(element) : "";
      if (!text) return;
      var badge = document.createElement("div");
      badge.className = "hbe-kommentar-badge";
      badge.textContent = "\uD83D\uDCAC"; // Sprechblase
      badge.title = text;
      badge.addEventListener("click", function (event) {
        event.stopPropagation();
        open(element);
      });
      overlays.add(element, COMMENT_OVERLAY, { position: { top: -10, right: 8 }, html: badge });
    }

    function renderAll() {
      overlays.remove({ type: COMMENT_OVERLAY });
      elementRegistry.getAll().forEach(render);
    }

    eventBus.on("import.done", renderAll);
    eventBus.on("elements.changed", function (event) {
      event.elements.forEach(function (element) {
        // Gelöschte Elemente sind nicht mehr registriert; ihre Symbole entfernt bpmn-js selbst.
        if (elementRegistry.get(element.id)) render(element);
      });
    });

    this.open = function (id) {
      var element = elementRegistry.get(id);
      if (element) open(element);
    };

    // Setzt den Kommentar (leerer Text löscht ihn). Weitere Dokumentationseinträge bleiben erhalten.
    this.set = function (id, text) {
      var element = elementRegistry.get(id);
      if (!element || self.readOnly) return;
      text = (text || "").trim();
      if (text === commentOf(element)) return;
      var bo = element.businessObject;
      var docs = (bo.documentation || []).slice();
      if (text) {
        var doc = bpmnFactory.create("bpmn:Documentation", { text: text });
        if (docs.length) docs[0] = doc; else docs.push(doc);
      } else if (docs.length) {
        docs.shift();
      }
      modeling.updateModdleProperties(element, bo, { documentation: docs });
    };

    contextPad.registerProvider(this);
    palette.registerProvider(this);

    this.getContextPadEntries = function (element) {
      if (!canComment(element)) return {};
      return {
        "hbe-kommentar": {
          group: "edit",
          className: "hbe-icon-kommentar",
          title: commentOf(element) ? "Kommentar bearbeiten" : "Kommentar hinterlegen",
          action: { click: function () { open(element); } },
        },
      };
    };

    this.getPaletteEntries = function () {
      function start(event) {
        // Den Namensraum für hbe:freierText im Dokument anmelden, sonst geht das Attribut beim Speichern verloren.
        bpmnjs.getDefinitions().$attrs["xmlns:hbe"] = HBE_NS;
        var shape = elementFactory.createShape({ type: "bpmn:TextAnnotation", width: 160, height: 40 });
        shape.businessObject.$attrs[FREE_TEXT_ATTR] = "true";
        create.start(event, shape);
      }
      return {
        "hbe-create-free-text": {
          group: "artifact",
          className: "hbe-icon-freitext",
          title: "Kommentar als freien Text anlegen",
          action: { dragstart: start, click: start },
        },
      };
    };
  }
  Comments.$inject = [
    "eventBus", "overlays", "elementRegistry", "contextPad", "palette", "create", "elementFactory", "modeling", "bpmnFactory",
    "bpmnRenderer", "bpmnjs",
  ];

  var CommentModule = { __init__: ["hbeComments"], hbeComments: ["type", Comments] };

  // Symbol für vertikale Pools: das Pool-Symbol um 90° gedreht. Dazu die Kommentar-Symbole.
  function addStyles() {
    if (document.getElementById("hbe-bpmn-styles")) return;
    var style = document.createElement("style");
    style.id = "hbe-bpmn-styles";
    style.textContent = [
      ".hbe-icon-vertical::before { display: inline-block; transform: rotate(90deg); }",
      ".hbe-icon-freitext::before { content: 'T'; font: bold 22px/1 Georgia, serif; }",
      ".hbe-icon-kommentar::before { content: '\\1F4AC'; font-size: 15px; line-height: 22px; }",
      ".hbe-kommentar-badge { cursor: pointer; font-size: 14px; line-height: 1; padding: 2px 3px;",
      "  background: #fff8c5; border: 1px solid #d4a72c; border-radius: 6px; box-shadow: 0 1px 2px rgba(0,0,0,.2); }",
      ".hbe-kommentar-badge:hover { background: #fff1a8; }",
    ].join("\n");
    document.head.appendChild(style);
  }

  // Rasterpunkte im Hintergrund der Zeichenfläche. Der Abstand entspricht dem Fangraster von
  // bpmn-js (10 px), damit Elemente genau auf den Punkten einrasten. Bei kleinem Zoom wird der
  // Abstand verdoppelt, damit die Punkte nicht zu einer grauen Fläche verschmelzen.
  // Die Ebene liegt ausserhalb der Diagrammebene und erscheint deshalb nicht im SVG-Export.
  var SVG_NS = "http://www.w3.org/2000/svg";
  var GRID_SPACING = 10;
  var GRID_MIN_SCREEN_SPACING = 8;
  var GRID_STORAGE_KEY = "hbe.bpmn.raster";
  var gridCounter = 0;

  function gridPreference() {
    try {
      return window.localStorage.getItem(GRID_STORAGE_KEY) !== "aus";
    } catch (_) {
      return true;
    }
  }

  function storeGridPreference(visible) {
    try {
      window.localStorage.setItem(GRID_STORAGE_KEY, visible ? "an" : "aus");
    } catch (_) {
      // Ohne Speicher bleibt die Einstellung nur bis zum Neuladen erhalten.
    }
  }

  function svg(name, attrs) {
    var node = document.createElementNS(SVG_NS, name);
    Object.keys(attrs).forEach(function (key) { node.setAttribute(key, attrs[key]); });
    return node;
  }

  function Grid(canvas, eventBus) {
    var id = "hbe-raster-" + (++gridCounter);
    var layer = canvas.getLayer("hbe-raster", -1000);
    var dot = svg("circle", { cx: 0, cy: 0, r: 1, fill: "#b8c0cc" });
    var pattern = svg("pattern", { id: id, patternUnits: "userSpaceOnUse" });
    var defs = svg("defs", {});
    var rect = svg("rect", { fill: "url(#" + id + ")", "pointer-events": "none" });
    pattern.appendChild(dot);
    defs.appendChild(pattern);
    layer.appendChild(defs);
    layer.appendChild(rect);

    var visible = gridPreference();

    function update(viewbox) {
      if (!visible) return;
      viewbox = viewbox || canvas.viewbox();
      var scale = viewbox.scale || 1;
      var spacing = GRID_SPACING;
      while (spacing * scale < GRID_MIN_SCREEN_SPACING) spacing *= 2;
      // Punkte bleiben auf dem Bildschirm etwa gleich gross, egal wie stark gezoomt ist.
      dot.setAttribute("r", String(Math.min(1.2 / scale, spacing / 4)));
      pattern.setAttribute("width", spacing);
      pattern.setAttribute("height", spacing);
      // Das Rechteck deckt den sichtbaren Ausschnitt ab, auf das Raster ausgerichtet.
      var x = Math.floor(viewbox.x / spacing) * spacing - spacing;
      var y = Math.floor(viewbox.y / spacing) * spacing - spacing;
      rect.setAttribute("x", x);
      rect.setAttribute("y", y);
      rect.setAttribute("width", Math.ceil(viewbox.width / spacing) * spacing + 3 * spacing);
      rect.setAttribute("height", Math.ceil(viewbox.height / spacing) * spacing + 3 * spacing);
    }

    function apply() {
      layer.style.display = visible ? "" : "none";
      update();
    }

    eventBus.on("canvas.viewbox.changed", function (event) { update(event.viewbox); });
    eventBus.on("canvas.resized", function () { update(); });
    eventBus.on("import.done", function () { update(); });

    this.isVisible = function () { return visible; };
    this.toggle = function (value) {
      visible = typeof value === "boolean" ? value : !visible;
      storeGridPreference(visible);
      apply();
      return visible;
    };

    apply();
  }

  Grid.$inject = ["canvas", "eventBus"];

  var GridModule = { __init__: ["hbeGrid"], hbeGrid: ["type", Grid] };

  var loading = null;

  function loadLibrary() {
    addStyles();
    if (window.BpmnJS) return Promise.resolve();
    if (loading) return loading;
    var link = document.createElement("link");
    link.rel = "stylesheet";
    link.href = BASE + "bpmn.css";
    document.head.appendChild(link);
    loading = new Promise(function (resolve, reject) {
      var script = document.createElement("script");
      script.src = BASE + "bpmn.js";
      script.onload = function () { resolve(); };
      script.onerror = function () {
        loading = null;
        script.remove();
        reject(new Error("Der BPMN-Editor konnte nicht geladen werden."));
      };
      document.head.appendChild(script);
    });
    return loading;
  }

  // Es ist immer höchstens ein Editor offen.
  var current = null;

  function reportError(onError, prefix, err) {
    var message = err && err.message ? err.message : String(err);
    onError(prefix + message);
  }

  function emitChange(editor) {
    editor.modeler.saveXML({ format: true }).then(function (result) {
      if (current === editor) editor.onChange(result.xml);
    });
  }

  function importXml(editor, xml, onDone) {
    return editor.modeler.importXML(xml).then(function (result) {
      if (current !== editor) return;
      editor.modeler.get("canvas").zoom("fit-viewport", "auto");
      if (result.warnings && result.warnings.length) {
        editor.onError("Diagramm mit " + result.warnings.length + " Warnung(en) geladen; nicht alle Elemente werden unterstützt.");
      }
      if (onDone) onDone();
    });
  }

  function beforeUnload(event) {
    if (current && current.dirty) {
      event.preventDefault();
      event.returnValue = "";
    }
  }

  function keydown(event) {
    if (!current) return;
    if ((event.ctrlKey || event.metaKey) && !event.shiftKey && !event.altKey && event.key.toLowerCase() === "s") {
      event.preventDefault();
      current.onSave();
    }
  }

  window.addEventListener("beforeunload", beforeUnload);
  window.addEventListener("keydown", keydown);

  function download(name, content, type) {
    var url = URL.createObjectURL(new Blob([content], { type: type }));
    var a = document.createElement("a");
    a.href = url;
    a.download = name;
    document.body.appendChild(a);
    a.click();
    a.remove();
    setTimeout(function () { URL.revokeObjectURL(url); }, 1000);
  }

  function safeFileName(name) {
    return (name || "diagramm").replace(/[\\/:*?"<>|]+/g, "_").trim() || "diagramm";
  }

  window.hbeBpmn = {
    // Erstellt den Editor im Element `container` und lädt das XML.
    // onChange(xml) bei jeder Änderung, onSave() bei Strg+S, onError(text) bei Problemen,
    // onSimulation(aktiv) beim Ein- und Ausschalten der Token-Simulation,
    // onComment(id, bezeichnung, text) zum Bearbeiten des hinterlegten Kommentars eines Elements.
    mount: function (container, xml, onChange, onSave, onError, onSimulation, onComment) {
      this.destroy();
      var editor = {
        modeler: null, onChange: onChange, onSave: onSave, onError: onError, onSimulation: onSimulation,
        dirty: false, simulating: false,
      };
      current = editor;
      // Quelle für "Bild kopieren" und den PNG/JPG-Export (public/diagramm-bild.js).
      container.hbeBildQuelle = function () {
        if (current !== editor || !editor.modeler) return Promise.reject(new Error("Der Editor ist noch nicht bereit."));
        return editor.modeler.saveSVG().then(function (result) { return result.svg; });
      };
      loadLibrary()
        .then(function () {
          if (current !== editor) return;
          editor.modeler = new window.BpmnJS({
            container: container,
            additionalModules: [window.BpmnTokenSimulation, OrientationModule, GridModule, CommentModule, { translate: ["value", translate] }],
          });
          var comments = editor.modeler.get("hbeComments");
          comments.onEdit = onComment;
          editor.modeler.on("tokenSimulation.toggleMode", function (event) {
            editor.simulating = !!event.active;
            comments.readOnly = editor.simulating;
            if (current === editor) editor.onSimulation(editor.simulating);
          });
          editor.modeler.on("commandStack.changed", function (event) {
            // Beim Laden wird der Verlauf geleert; das ist keine Änderung.
            if (event.trigger === "clear") return;
            editor.dirty = true;
            emitChange(editor);
          });
          return importXml(editor, xml);
        })
        .catch(function (err) {
          if (current === editor) reportError(onError, "", err);
        });
    },

    destroy: function () {
      if (current && current.modeler) current.modeler.destroy();
      current = null;
    },

    markSaved: function () {
      if (current) current.dirty = false;
    },

    undo: function () {
      if (current && current.modeler && !current.simulating) current.modeler.get("commandStack").undo();
    },

    redo: function () {
      if (current && current.modeler && !current.simulating) current.modeler.get("commandStack").redo();
    },

    // Schaltet die Token-Simulation ein oder aus. Im Simulationsmodus ist das Modell gesperrt;
    // ein Klick auf das Play-Symbol am Startereignis schickt einen Token durch den Prozess.
    toggleSimulation: function () {
      if (current && current.modeler) current.modeler.get("toggleMode").toggleMode();
    },

    // Blendet die Rasterpunkte ein oder aus und merkt sich die Wahl im Browser.
    // Gibt zurück, ob das Raster jetzt sichtbar ist.
    toggleGrid: function () {
      if (current && current.modeler) return current.modeler.get("hbeGrid").toggle();
      var visible = !gridPreference();
      storeGridPreference(visible);
      return visible;
    },

    // Ob das Raster sichtbar ist (gespeicherte Wahl, Standard: sichtbar).
    gridVisible: function () {
      return gridPreference();
    },

    // Setzt den hinterlegten Kommentar eines Elements; ein leerer Text löscht ihn.
    setComment: function (id, text) {
      if (current && current.modeler && !current.simulating) current.modeler.get("hbeComments").set(id, text);
    },

    zoom: function (step) {
      if (!current || !current.modeler) return;
      if (step === 0) current.modeler.get("canvas").zoom("fit-viewport", "auto");
      else current.modeler.get("zoomScroll").stepZoom(step);
    },

    // Öffnet die Dateiauswahl und ersetzt das Diagramm durch die gewählte .bpmn-Datei.
    importFile: function () {
      var editor = current;
      if (!editor || !editor.modeler || editor.simulating) return;
      var input = document.createElement("input");
      input.type = "file";
      input.accept = ".bpmn,.xml,application/xml,text/xml";
      input.onchange = function () {
        var file = input.files && input.files[0];
        if (!file) return;
        file.text().then(function (text) {
          return importXml(editor, text, function () {
            // Ein Import zählt als Änderung, die gespeichert werden muss.
            editor.dirty = true;
            editor.onChange(text);
          });
        }).catch(function (err) {
          reportError(editor.onError, "Import fehlgeschlagen: ", err);
        });
      };
      input.click();
    },

    exportXml: function (name) {
      var editor = current;
      if (!editor || !editor.modeler) return;
      editor.modeler.saveXML({ format: true })
        .then(function (result) { download(safeFileName(name) + ".bpmn", result.xml, "application/xml"); })
        .catch(function (err) { reportError(editor.onError, "Export fehlgeschlagen: ", err); });
    },

    exportSvg: function (name) {
      var editor = current;
      if (!editor || !editor.modeler) return;
      editor.modeler.saveSVG()
        .then(function (result) { download(safeFileName(name) + ".svg", result.svg, "image/svg+xml"); })
        .catch(function (err) { reportError(editor.onError, "Export fehlgeschlagen: ", err); });
    },
  };
})();
