// Fenêtre du Vectorisateur : déposer une image, la tracer, régler le lissage,
// enregistrer en SVG, PNG ou PDF à la taille du tirage, recommencer.
const { invoke } = window.__TAURI__.core;
const $ = (id) => document.getElementById(id);
const vues = $("vues");
const PPP = 300;
const FORMATS = { svg: "SVG", png: "PNG", pdf: "PDF" };

let fichierCourant = null;
let resultat = null; // dernier tracé reçu
let nomCourant = "dessin";
let urlOriginal = null;
let numeroTrace = 0; // pour ignorer un tracé dépassé (nouvelle image, autre lissage)

const niveau = () => document.querySelector("input[name=niveau]:checked").value;

async function ouvrir(fichier) {
  if (!fichier || (!/\.(png|jpe?g|webp|bmp)$/i.test(fichier.name) && !fichier.type.startsWith("image/"))) {
    return montrerMessage("Ce fichier n'est pas une image PNG, JPG, WEBP ou BMP.", true);
  }
  vider();
  fichierCourant = fichier;
  nomCourant = (fichier.name || "dessin").replace(/\.[^.]+$/, "");
  vues.classList.remove("vide");
  $("reset").disabled = false;
  urlOriginal = URL.createObjectURL(fichier);
  const img = new Image();
  img.src = urlOriginal;
  $("cadre-original").append(img);
  await tracer();
}

async function tracer() {
  if (!fichierCourant) return;
  const numero = ++numeroTrace;
  $("cadre-resultat").classList.add("attente");
  $("exporter").disabled = true;
  montrerMessage("Tracé en cours…");
  try {
    const octets = new Uint8Array(await fichierCourant.arrayBuffer());
    const r = await invoke("vectoriser", octets, { headers: { niveau: niveau() } });
    if (numero !== numeroTrace) return; // dépassé entre-temps
    resultat = r;
    $("cadre-resultat").innerHTML = r.svg;
    $("info-taille").textContent = `${r.largeur} × ${r.hauteur} px`;
    $("info-mode").textContent = r.mode === "aplats" ? "Logo / aplats" : "Illustration";
    $("info-couleurs").textContent = r.couleurs.length ? String(r.couleurs.length) : "nuances libres";
    $("info-formes").textContent = r.formes.toLocaleString("fr-FR");
    $("info-temps").textContent = `${(r.millisecondes / 1000).toLocaleString("fr-FR", { maximumFractionDigits: 2 })} s`;
    $("exporter").disabled = false;
    montrerMessage("");
    majDimensions();
  } catch (e) {
    if (numero === numeroTrace) montrerMessage(String(e), true);
  } finally {
    if (numero === numeroTrace) $("cadre-resultat").classList.remove("attente");
  }
}

// Vide les deux vues et les informations.
function vider() {
  numeroTrace++;
  fichierCourant = null;
  resultat = null;
  if (urlOriginal) URL.revokeObjectURL(urlOriginal);
  urlOriginal = null;
  $("cadre-original").innerHTML = "";
  $("cadre-resultat").innerHTML = "";
  $("cadre-resultat").classList.remove("attente");
  for (const id of ["info-taille", "info-mode", "info-couleurs", "info-formes", "info-temps"]) $(id).textContent = "—";
  $("exporter").disabled = true;
  $("choisir").value = ""; // permet de rechoisir le même fichier
  montrerMessage("");
  majDimensions();
}

// Bouton « Nouvelle image » : tout effacer et revenir à la zone de dépôt.
$("reset").addEventListener("click", () => {
  vider();
  vues.classList.add("vide");
  $("reset").disabled = true;
});

// Lissage : retracer l'image en cours avec le nouveau niveau.
document.querySelectorAll("input[name=niveau]").forEach((r) => r.addEventListener("change", tracer));

// Format et taille du tirage.
function largeurCm() {
  const v = parseFloat(String($("largeur").value).replace(",", "."));
  return Number.isFinite(v) ? v : NaN;
}
function majDimensions() {
  const format = $("format").value;
  $("exporter").textContent = `Enregistrer en ${FORMATS[format]}`;
  const cm = largeurCm();
  document.querySelectorAll(".raccourcis button").forEach((b) => b.classList.toggle("actif", parseFloat(b.dataset.cm) === cm));
  if (!(cm >= 1 && cm <= 200)) {
    $("dimensions").textContent = "Largeur entre 1 et 200 cm.";
    return;
  }
  if (!resultat) {
    $("dimensions").textContent = "—";
    return;
  }
  const hcm = (cm * resultat.hauteur) / resultat.largeur;
  const f = (v) => v.toLocaleString("fr-FR", { maximumFractionDigits: 1 });
  let texte = `Tirage : ${f(cm)} × ${f(hcm)} cm`;
  if (format === "png") {
    const px = (v) => Math.round((v / 2.54) * PPP).toLocaleString("fr-FR");
    texte += ` · ${px(cm)} × ${px(hcm)} px à ${PPP} ppp`;
  }
  $("dimensions").textContent = texte;
}
$("format").addEventListener("change", majDimensions);
$("largeur").addEventListener("input", majDimensions);
document.querySelectorAll(".raccourcis button").forEach((b) =>
  b.addEventListener("click", () => {
    $("largeur").value = b.dataset.cm;
    majDimensions();
  })
);

function montrerMessage(texte, erreur = false) {
  $("message").textContent = texte;
  $("message").classList.toggle("erreur", erreur);
}

let minuteurNotif;
function notifier(titre, texte, erreur = false) {
  $("notif-titre").textContent = titre;
  $("notif-texte").textContent = texte;
  $("notification").classList.toggle("erreur", erreur);
  $("notification").hidden = false;
  clearTimeout(minuteurNotif);
  minuteurNotif = setTimeout(() => ($("notification").hidden = true), 6000);
}

// Déposer
["dragenter", "dragover"].forEach((t) => vues.addEventListener(t, (e) => { e.preventDefault(); vues.classList.add("survol"); }));
["dragleave", "drop"].forEach((t) => vues.addEventListener(t, (e) => { e.preventDefault(); vues.classList.remove("survol"); }));
vues.addEventListener("drop", (e) => ouvrir(e.dataTransfer.files[0]));
// Coller
window.addEventListener("paste", (e) => {
  const f = [...e.clipboardData.items].find((i) => i.type.startsWith("image/"))?.getAsFile();
  if (f) ouvrir(new File([f], "image-collee.png", { type: f.type }));
});
// Choisir
$("choisir").addEventListener("change", (e) => ouvrir(e.target.files[0]));

// Enregistrer : fenêtre « Enregistrer sous » de Windows, puis notification.
$("exporter").addEventListener("click", async () => {
  if (!resultat) return;
  const cm = largeurCm();
  if (!(cm >= 1 && cm <= 200)) return notifier("Largeur du tirage incorrecte", "Indique une largeur entre 1 et 200 cm.", true);
  const format = $("format").value;
  $("exporter").disabled = true;
  $("exporter").textContent = "Enregistrement…";
  try {
    const chemin = await invoke("exporter", { svg: resultat.svg, nom: `${nomCourant}-vectorise`, format, largeurCm: cm });
    if (chemin) notifier(`✓ ${FORMATS[format]} enregistré sur ton ordinateur`, chemin);
  } catch (e) {
    notifier("L'enregistrement a échoué", String(e), true);
  } finally {
    $("exporter").disabled = !resultat;
    majDimensions();
  }
});

majDimensions();
