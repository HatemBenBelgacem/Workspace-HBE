// Diagramme als Bild (PNG oder JPG) kopieren oder herunterladen.
//
// Rust ruft `window.hbeBild.ausgeben` auf (siehe src/components/diagramm_bild.rs).
// Quelle ist ein Element der Seite:
// - Hat es eine Funktion `hbeBildQuelle` (gesetzt vom BPMN-Editor in bpmn-editor.js), liefert diese
//   das SVG als Text.
// - Sonst wird das erste <svg> darin verwendet. Die Farben kommen dort aus Tailwind-Klassen; sie
//   werden vor dem Umwandeln als feste Werte in das SVG geschrieben, weil ein Bild kein CSS der Seite sieht.
(function () {
  "use strict";

  // Schärfe: zwei Bildpunkte pro Pixel, aber nicht grösser als die Browser-Grenze für Leinwände.
  var SCALE = 2;
  var MAX_SIDE = 16000;
  var MAX_AREA = 120000000;
  var BACKGROUND = "#ffffff";

  var STYLE_PROPS = [
    "fill", "fill-opacity", "fill-rule",
    "stroke", "stroke-opacity", "stroke-width", "stroke-dasharray", "stroke-linecap", "stroke-linejoin",
    "opacity", "visibility", "display",
    "font-family", "font-size", "font-weight", "font-style",
    "text-anchor", "dominant-baseline", "letter-spacing",
  ];

  function safeFileName(name) {
    return (name || "diagramm").replace(/[\\/:*?"<>|]+/g, "_").trim() || "diagramm";
  }

  // SVG-Element der Seite mit festen Stilwerten als Text.
  function inlineSvg(svg) {
    var clone = svg.cloneNode(true);
    var originals = [svg].concat(Array.prototype.slice.call(svg.querySelectorAll("*")));
    var copies = [clone].concat(Array.prototype.slice.call(clone.querySelectorAll("*")));
    for (var i = 0; i < originals.length; i++) {
      var computed = window.getComputedStyle(originals[i]);
      var style = "";
      for (var j = 0; j < STYLE_PROPS.length; j++) {
        var value = computed.getPropertyValue(STYLE_PROPS[j]);
        if (value) style += STYLE_PROPS[j] + ":" + value + ";";
      }
      copies[i].setAttribute("style", style);
      copies[i].removeAttribute("class");
    }
    // Tooltips gehören nicht ins Bild.
    Array.prototype.forEach.call(clone.querySelectorAll("title"), function (t) { t.remove(); });
    clone.setAttribute("xmlns", "http://www.w3.org/2000/svg");
    var box = svg.viewBox && svg.viewBox.baseVal;
    if (!clone.getAttribute("width") && box) clone.setAttribute("width", box.width);
    if (!clone.getAttribute("height") && box) clone.setAttribute("height", box.height);
    return new XMLSerializer().serializeToString(clone);
  }

  function svgText(element) {
    if (!element) return Promise.reject(new Error("Kein Diagramm gefunden."));
    if (typeof element.hbeBildQuelle === "function") return element.hbeBildQuelle();
    var svg = element.tagName && element.tagName.toLowerCase() === "svg" ? element : element.querySelector("svg");
    if (!svg) return Promise.reject(new Error("Kein Diagramm gefunden."));
    return Promise.resolve(inlineSvg(svg));
  }

  // Grösse des SVG aus width/height oder viewBox.
  function svgSize(text) {
    var root = new DOMParser().parseFromString(text, "image/svg+xml").documentElement;
    var width = parseFloat(root.getAttribute("width"));
    var height = parseFloat(root.getAttribute("height"));
    var viewBox = (root.getAttribute("viewBox") || "").trim().split(/[\s,]+/).map(parseFloat);
    if (!(width > 0) && viewBox.length === 4) width = viewBox[2];
    if (!(height > 0) && viewBox.length === 4) height = viewBox[3];
    if (!(width > 0) || !(height > 0)) throw new Error("Die Grösse des Diagramms ist unbekannt.");
    return { width: width, height: height };
  }

  function rasterize(text, type) {
    var size = svgSize(text);
    var scale = Math.min(
      SCALE,
      MAX_SIDE / size.width,
      MAX_SIDE / size.height,
      Math.sqrt(MAX_AREA / (size.width * size.height))
    );
    var url = URL.createObjectURL(new Blob([text], { type: "image/svg+xml;charset=utf-8" }));
    return new Promise(function (resolve, reject) {
      var img = new Image();
      img.onload = function () {
        try {
          var canvas = document.createElement("canvas");
          canvas.width = Math.max(1, Math.round(size.width * scale));
          canvas.height = Math.max(1, Math.round(size.height * scale));
          var ctx = canvas.getContext("2d");
          // Weisser Hintergrund: JPG kennt keine Transparenz, und in Word & Co. wirkt es so auch bei PNG sauber.
          ctx.fillStyle = BACKGROUND;
          ctx.fillRect(0, 0, canvas.width, canvas.height);
          ctx.drawImage(img, 0, 0, canvas.width, canvas.height);
          canvas.toBlob(function (blob) {
            if (blob) resolve(blob);
            else reject(new Error("Das Bild konnte nicht erzeugt werden."));
          }, type, 0.92);
        } catch (err) {
          reject(err);
        } finally {
          URL.revokeObjectURL(url);
        }
      };
      img.onerror = function () {
        URL.revokeObjectURL(url);
        reject(new Error("Das Diagramm konnte nicht in ein Bild umgewandelt werden."));
      };
      img.src = url;
    });
  }

  function download(name, blob) {
    var url = URL.createObjectURL(blob);
    var a = document.createElement("a");
    a.href = url;
    a.download = name;
    document.body.appendChild(a);
    a.click();
    a.remove();
    setTimeout(function () { URL.revokeObjectURL(url); }, 1000);
  }

  function message(err) {
    return (err && err.message) || String(err);
  }

  window.hbeBild = {
    // aktion: "kopieren" (PNG in die Zwischenablage), "png" oder "jpg" (herunterladen).
    // onDone(ok, text) meldet das Ergebnis für die Oberfläche.
    ausgeben: function (element, name, aktion, onDone) {
      var done = typeof onDone === "function" ? onDone : function () {};
      var file = safeFileName(name);

      if (aktion === "kopieren") {
        var png = svgText(element).then(function (text) { return rasterize(text, "image/png"); });
        var canCopy = window.isSecureContext && navigator.clipboard && navigator.clipboard.write
          && typeof window.ClipboardItem === "function";
        if (!canCopy) {
          png.then(function (blob) {
            download(file + ".png", blob);
            done(false, "Der Browser erlaubt hier kein Kopieren von Bildern. Das Bild wurde als PNG heruntergeladen.");
          }).catch(function (err) { done(false, "Bild fehlgeschlagen: " + message(err)); });
          return;
        }
        // ClipboardItem sofort im Klick anlegen und das Bild als Promise übergeben (nötig für Safari).
        navigator.clipboard.write([new window.ClipboardItem({ "image/png": png })])
          .then(function () { done(true, "Bild in die Zwischenablage kopiert."); })
          .catch(function (err) {
            png.then(function (blob) {
              download(file + ".png", blob);
              done(false, "Kopieren nicht möglich (" + message(err) + "). Das Bild wurde als PNG heruntergeladen.");
            }).catch(function (err2) { done(false, "Bild fehlgeschlagen: " + message(err2)); });
          });
        return;
      }

      var jpg = aktion === "jpg";
      svgText(element)
        .then(function (text) { return rasterize(text, jpg ? "image/jpeg" : "image/png"); })
        .then(function (blob) {
          download(file + (jpg ? ".jpg" : ".png"), blob);
          done(true, jpg ? "JPG heruntergeladen." : "PNG heruntergeladen.");
        })
        .catch(function (err) { done(false, "Bild fehlgeschlagen: " + message(err)); });
    },
  };
})();
