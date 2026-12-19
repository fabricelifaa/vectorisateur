// Fenêtre du Vectorisateur : déposer une image, la tracer, afficher, enregistrer, recommencer.
const { invoke } = window.__TAURI__.core;
const $ = (id) => document.getElementById(id);
const vues = $("vues");
let svgCourant = null;
let nomCourant = "dessin";
let urlOriginal = null;
let numeroTrace = 0; // pour ignorer un tracé lancé avant un « Nouvelle image »

async function traiter(fichier) {
  if (!fichier || (!/\.(png|jpe?g|webp|bmp)$/i.test(fichier.name) && !fichier.type.startsWith("image/"))) {
    return montrerMessage("Ce fichier n'est pas une image PNG, JPG, WEBP ou BMP.", true);
  }
  vider();
  const numero = ++numeroTrace;
  nomCourant = (fichier.name || "dessin").replace(/\.[^.]+$/, "");
  vues.classList.remove("vide");
  $("reset").disabled = false;
  urlOriginal = URL.createObjectURL(fichier);
  const img = new Image();
  img.src = urlOriginal;
  $("cadre-original").append(img);
  $("cadre-resultat").classList.add("attente");
  montrerMessage("Tracé en cours…");

  try {
    const octets = new Uint8Array(await fichier.arrayBuffer());
    const r = await invoke("vectoriser", octets, { headers: { reglages: "{}" } });
    if (numero !== numeroTrace) return; // l'image a été remplacée entre-temps
    svgCourant = r.svg;
    $("cadre-resultat").innerHTML = r.svg;
    $("info-taille").textContent = `${r.largeur} × ${r.hauteur} px`;
    $("info-mode").textContent = r.mode === "aplats" ? "Logo / aplats" : "Illustration";
    $("info-couleurs").textContent = r.couleurs.length ? String(r.couleurs.length) : "nuances libres";
    $("info-formes").textContent = r.formes.toLocaleString("fr-FR");
    $("info-temps").textContent = `${(r.millisecondes / 1000).toLocaleString("fr-FR", { maximumFractionDigits: 2 })} s`;
    $("exporter").disabled = false;
    montrerMessage("");
  } catch (e) {
    if (numero === numeroTrace) montrerMessage(String(e), true);
  } finally {
    if (numero === numeroTrace) $("cadre-resultat").classList.remove("attente");
  }
}

// Vide les deux vues et les informations.
function vider() {
  numeroTrace++;
  svgCourant = null;
  if (urlOriginal) URL.revokeObjectURL(urlOriginal);
  urlOriginal = null;
  $("cadre-original").innerHTML = "";
  $("cadre-resultat").innerHTML = "";
  $("cadre-resultat").classList.remove("attente");
  for (const id of ["info-taille", "info-mode", "info-couleurs", "info-formes", "info-temps"]) $(id).textContent = "—";
  $("exporter").disabled = true;
  $("choisir").value = ""; // permet de rechoisir le même fichier
  montrerMessage("");
}

// Bouton « Nouvelle image » : tout effacer et revenir à la zone de dépôt.
$("reset").addEventListener("click", () => {
  vider();
  vues.classList.add("vide");
  $("reset").disabled = true;
});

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
vues.addEventListener("drop", (e) => traiter(e.dataTransfer.files[0]));
// Coller
window.addEventListener("paste", (e) => {
  const f = [...e.clipboardData.items].find((i) => i.type.startsWith("image/"))?.getAsFile();
  if (f) traiter(new File([f], "image-collee.png", { type: f.type }));
});
// Choisir
$("choisir").addEventListener("change", (e) => traiter(e.target.files[0]));

// Enregistrer : fenêtre « Enregistrer sous » de Windows, puis notification.
$("exporter").addEventListener("click", async () => {
  if (!svgCourant) return;
  $("exporter").disabled = true;
  try {
    const chemin = await invoke("enregistrer_svg", { svg: svgCourant, nom: `${nomCourant}-vectorise` });
    if (chemin) notifier("✓ Fichier enregistré sur ton ordinateur", chemin);
  } catch (e) {
    notifier("L'enregistrement a échoué", String(e), true);
  } finally {
    $("exporter").disabled = !svgCourant;
  }
});
