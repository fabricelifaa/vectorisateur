// Fenêtre du Vectorisateur (étape 1) : déposer une image, la tracer, afficher, enregistrer.
const { invoke } = window.__TAURI__.core;
const $ = (id) => document.getElementById(id);
const vues = $("vues");
let svgCourant = null;
let nomCourant = "dessin";

async function traiter(fichier) {
  if (!fichier || !/\.(png|jpe?g|webp|bmp)$/i.test(fichier.name) && !fichier.type.startsWith("image/")) {
    return montrerMessage("Ce fichier n'est pas une image PNG, JPG, WEBP ou BMP.", true);
  }
  nomCourant = (fichier.name || "dessin").replace(/\.[^.]+$/, "");
  vues.classList.remove("vide");
  $("cadre-original").innerHTML = "";
  const img = new Image();
  img.src = URL.createObjectURL(fichier);
  $("cadre-original").append(img);
  $("cadre-resultat").classList.add("attente");
  $("exporter").disabled = true;
  montrerMessage("Tracé en cours…");

  try {
    const octets = new Uint8Array(await fichier.arrayBuffer());
    const r = await invoke("vectoriser", octets);
    svgCourant = r.svg;
    $("cadre-resultat").innerHTML = r.svg;
    const svg = $("cadre-resultat").querySelector("svg");
    if (svg && !svg.hasAttribute("viewBox")) svg.setAttribute("viewBox", `0 0 ${r.largeur} ${r.hauteur}`);
    $("info-taille").textContent = `${r.largeur} × ${r.hauteur} px`;
    $("info-formes").textContent = r.formes.toLocaleString("fr-FR");
    $("info-temps").textContent = `${(r.millisecondes / 1000).toLocaleString("fr-FR", { maximumFractionDigits: 2 })} s`;
    $("exporter").disabled = false;
    montrerMessage("");
  } catch (e) {
    montrerMessage(String(e), true);
  } finally {
    $("cadre-resultat").classList.remove("attente");
  }
}

function montrerMessage(texte, erreur = false) {
  $("message").textContent = texte;
  $("message").classList.toggle("erreur", erreur);
}

// Déposer
["dragenter", "dragover"].forEach((t) => vues.addEventListener(t, (e) => { e.preventDefault(); vues.classList.add("survol"); }));
["dragleave", "drop"].forEach((t) => vues.addEventListener(t, (e) => { e.preventDefault(); vues.classList.remove("survol"); }));
vues.addEventListener("drop", (e) => traiter(e.dataTransfer.files[0]));
// Coller
window.addEventListener("paste", (e) => {
  const f = [...e.clipboardData.items].find((i) => i.type.startsWith("image/"))?.getAsFile();
  if (f) traiter(new File([f], "image-collee.png", { type: f.type }));
});
// Choisir
for (const id of ["choisir", "choisir2"]) $(id).addEventListener("change", (e) => traiter(e.target.files[0]));

// Enregistrer le SVG (passe par la fenêtre « Enregistrer sous » de Windows)
$("exporter").addEventListener("click", () => {
  if (!svgCourant) return;
  const a = document.createElement("a");
  a.href = URL.createObjectURL(new Blob([svgCourant], { type: "image/svg+xml" }));
  a.download = `${nomCourant}-vectorise.svg`;
  a.click();
  setTimeout(() => URL.revokeObjectURL(a.href), 1000);
});
