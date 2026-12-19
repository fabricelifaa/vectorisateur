// Fenêtre du Vectorisateur : déposer une image, la tracer, régler le lissage,
// enregistrer en SVG, PNG ou PDF à la taille d'origine de l'image, recommencer.
const { invoke } = window.__TAURI__.core;
const $ = (id) => document.getElementById(id);
const vues = $("vues");
const FORMATS = { svg: "SVG", png: "PNG", pdf: "PDF" };

let fichierCourant = null;
let resultat = null; // dernier tracé reçu
let nomCourant = "dessin";
let urlOriginal = null;
let numeroTrace = 0; // pour ignorer un tracé dépassé (nouvelle image, autre lissage)

const niveau = () => document.querySelector("input[name=niveau]:checked").value;
let etatIa = null; // carte graphique détectée, modèles installés
// Modèle d’IA à utiliser : seulement s’il est choisi et installé.
const iaActive = () => {
  const m = $("ia").value;
  return m && etatIa && etatIa[m] ? m : "";
};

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
    const ia = iaActive();
    if (ia) montrerMessage("Agrandissement par l’IA puis tracé…");
    const r = await invoke("vectoriser", octets, {
      headers: { niveau: niveau(), ia: ia || "aucune", economie: $("economie").checked ? "modeste" : "auto" },
    });
    if (numero !== numeroTrace) return; // dépassé entre-temps
    resultat = r;
    $("cadre-resultat").innerHTML = r.svg;
    $("info-taille").textContent = `${r.largeur} × ${r.hauteur} px`;
    $("info-mode").textContent = r.mode === "aplats" ? "Logo / aplats" : "Illustration";
    $("info-couleurs").textContent = r.couleurs.length ? String(r.couleurs.length) : "nuances libres";
    $("info-formes").textContent = r.formes.toLocaleString("fr-FR");
    $("info-temps").textContent = `${(r.millisecondes / 1000).toLocaleString("fr-FR", { maximumFractionDigits: 2 })} s`;
    $("info-ia").textContent = r.ia || "—";
    $("exporter").disabled = false;
    montrerMessage(r.ia && r.ia.includes("non utilisé") ? r.ia : "");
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
  for (const id of ["info-taille", "info-mode", "info-couleurs", "info-formes", "info-temps", "info-ia"]) $(id).textContent = "—";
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

// Format : le fichier garde la taille de l'image d'origine.
function majDimensions() {
  $("exporter").textContent = `Enregistrer en ${FORMATS[$("format").value]}`;
  $("dimensions").textContent = resultat
    ? `Taille d'origine : ${resultat.largeur.toLocaleString("fr-FR")} × ${resultat.hauteur.toLocaleString("fr-FR")} px`
    : "—";
}
$("format").addEventListener("change", majDimensions);

// --- Agrandissement IA -------------------------------------------------------
const NOMS_IA = { esrgan: "Real-ESRGAN", cugan: "Real-CUGAN" };
const PROFILS = { puissant: "puissant", moyen: "moyen", modeste: "modeste" };

async function chargerEtatIa() {
  try {
    etatIa = await invoke("etat_ia");
  } catch (e) {
    $("ia-machine").textContent = "Détection impossible : " + e;
    return;
  }
  const m = etatIa.machine;
  const go = (mo) => (mo / 1024).toLocaleString("fr-FR", { maximumFractionDigits: 0 });
  const video = m.memoire_video_mo >= 1000 ? ` (${go(m.memoire_video_mo)} Go)` : "";
  const profil = $("economie").checked ? "modeste (forcé)" : PROFILS[etatIa.profil];
  $("ia-machine").textContent = `PC détecté : ${m.carte}${video}, ${go(m.memoire_mo)} Go de mémoire → réglages ${profil}.`;
  majModuleIa();
}

function majModuleIa() {
  const m = $("ia").value;
  const installe = m && etatIa && etatIa[m];
  $("ia-module").hidden = !m || installe;
  $("ia-retirer").hidden = !installe;
  if (m && !installe) {
    $("ia-module-texte").textContent = `${NOMS_IA[m]} n’est pas encore installé. Téléchargement unique d’environ 44 Mo depuis la page officielle du modèle (environ 15 Mo gardés sur le disque). Ton image, elle, n’est jamais envoyée.`;
    $("ia-installer").textContent = `Télécharger ${NOMS_IA[m]}`;
  }
}

$("ia").addEventListener("change", () => {
  localStorage.setItem("ia", $("ia").value);
  majModuleIa();
  if (!$("ia").value || iaActive()) tracer();
});
$("economie").addEventListener("change", () => {
  localStorage.setItem("economie", $("economie").checked ? "1" : "");
  chargerEtatIa();
  if (iaActive()) tracer();
});
$("ia-installer").addEventListener("click", async () => {
  const m = $("ia").value;
  $("ia-installer").disabled = true;
  $("ia-installer").textContent = "Téléchargement en cours…";
  try {
    await invoke("installer_ia", { modele: m });
    notifier(`✓ ${NOMS_IA[m]} installé`, "L’IA sera utilisée pour les prochaines images.");
    await chargerEtatIa();
    tracer();
  } catch (e) {
    notifier("Installation impossible", String(e), true);
    majModuleIa();
  } finally {
    $("ia-installer").disabled = false;
  }
});
$("ia-retirer").addEventListener("click", async () => {
  const m = $("ia").value;
  try {
    await invoke("desinstaller_ia", { modele: m });
    notifier(`${NOMS_IA[m]} retiré`, "La place sur le disque est libérée.");
  } catch (e) {
    notifier("Impossible de retirer le modèle", String(e), true);
  }
  await chargerEtatIa();
});

$("ia").value = localStorage.getItem("ia") || "";
$("economie").checked = !!localStorage.getItem("economie");
if ($("ia").value) $("bloc-ia").open = true;
chargerEtatIa();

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
  const format = $("format").value;
  $("exporter").disabled = true;
  $("exporter").textContent = "Enregistrement…";
  try {
    const chemin = await invoke("exporter", { svg: resultat.svg, nom: `${nomCourant}-vectorise`, format });
    if (chemin) notifier(`✓ ${FORMATS[format]} enregistré sur ton ordinateur`, chemin);
  } catch (e) {
    notifier("L'enregistrement a échoué", String(e), true);
  } finally {
    $("exporter").disabled = !resultat;
    majDimensions();
  }
});

majDimensions();
