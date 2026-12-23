# GTA VI in Limba Romana (PC)

Traducere completa in limba romana pentru **Grand Theft Auto VI (PC)** — **572.131 de texte** (meniuri, harti, mesaje telefon, misiuni, articole, subtitrari si replici), fara modificarea fisierelor originale ale jocului.

> **Live-uri GTA VI in Romana, update-uri noi si ajutor la instalare pe TikTok:**
> **[Urmareste @cipriansimi pe TikTok](https://www.tiktok.com/@cipriansimi)**
>
> **Proiectul este 100% gratuit.** Daca vrei sa sustii munca si update-urile viitoare: **[PayPal (paypal.me/5imy)](https://paypal.me/5imy)**

---

## Descarcare Rapida (1 singur fisier)

> ### [DESCARCA GTA6-RO-Setup.exe (ULTIMA VERSIUNE)](https://github.com/cipriansimion2584-cmyk/gta6-ro/releases/latest)
>
> **IMPORTANT (pentru a evita eroarea "lipseste DLL"):**
> - Intra pe linkul de mai sus si, in josul paginii la **Assets**, descarca **`GTA6-RO-Setup.exe`** *(recomandat, nu trebuie dezarhivat!)* sau `GTA6-RO-v*.zip`.
> - **NU descarca din butonul verde `<> Code -> Download ZIP`** din partea de sus a paginii — acela contine doar codul sursa, fara instalator compilat!

---

## Cum se instaleaza (in 10 secunde, cu 1 click)

1. Descarca **`GTA6-RO-Setup.exe`** din [Releases](https://github.com/cipriansimion2584-cmyk/gta6-ro/releases/latest) si verifica optional integritatea cu fisierul `.sha256` alaturat, apoi da **dublu click** pe executabil.
   - *(Executabilele open-source fara certificat comercial de semnare pot afisa avertismentul de reputatie Windows SmartScreen „Unknown publisher”. Vezi sectiunea **Securitate & Integritate** de mai jos si [SECURITY_AND_ANTIVIRUS_REMEDIATION.md](SECURITY_AND_ANTIVIRUS_REMEDIATION.md).)*
2. Instalatorul cauta automat in **config-urile oficiale VODKA / VIctory-Bogdy, scurtaturile de pe Desktop & Start Menu si locatiile standard de jocuri** (`C:\Games`, `D:\Games`, `%USERPROFILE%\Games|Desktop|Downloads`, `%LOCALAPPDATA%\AmericasLauncher`), afisand porturile gasite si metoda activa (`mods\gta6_ro.dll` sau `winmm.dll`).
   - *(Daca portul tau este pe alta partitie fara scurtatura, apasa **`Alege manual (.exe)...`** si selecteaza `victory-amd.exe`, `victory.exe`, `VIctory-Bogdy-Launcher.exe`, `vodka.exe`, `PLAY.cmd`, `larp-launcher.exe`, `larp.exe`, `clancy.exe`, `darner.exe` sau `MiniXS.exe` — **NU** `game_scarlett_master.exe`! Alternativ, poti apasa explicit **`Scaneaza discuri`**.)*
3. **Alege ce sa fie tradus in romana:**
   - Toate cele **7 categorii** sunt bifate implicit (`Toate (7/7)`), dar poti debifa orice categorie vrei sa ramana in engleza (ex: apesi **`Doar Poveste`** pentru a pastra doar subtitrarile + misiunile, iar meniurile si pietonii raman in engleza):
     - `Subtitrari poveste & cutscene-uri` (`06_story_subtitles.tsv`)
     - `Obiective & indicatii misiuni` (`04_missions_gameplay.tsv`)
     - `Meniuri, setari, HUD & butoane` (`01_ui_prompts.tsv`)
     - `Mesaje SMS & tutoriale` (`02_gameplay_messages.tsv`)
     - `Replici pietoni / strada` (`07_ped_dialogue.tsv`)
     - `Social media & obiecte` (`05_world_items_social.tsv`)
     - `Articole stiri & documente` (`03_world_articles.tsv`)
   - *Daca debifezi ulterior o categorie deja instalata si apesi **`INSTALEAZA / ACTUALIZEAZA`**, instalatorul o elimina curat ca acea parte sa revina imediat in engleza.*
4. Apasa **`INSTALEAZA / ACTUALIZEAZA`** (sau **`Instaleaza / Actualizeaza in TOATE`** daca ai mai multe porturi), asteapta mesajul **`GATA — GTA VI in Limba Romana`** (`100%`) si porneste jocul normal! *(La trecerea de la vechiul `winmm.dll` spre `mods\gta6_ro.dll` pe `VIctory-Bogdy V2.7+`, instalatorul curata automat vechiul fisier ca sa nu existe dubluri.)*

> **Nu ti-a mers din prima?** Deschide din nou `GTA6-RO-Setup.exe` si apasa **`Diagnoza (De ce nu merge?)`** — verifica automat in 1 secunda integritatea SHA-256 a fisierului `winmm.dll` / `gta6_ro.dll`, ce categorii TSV sunt active si ce scrie in `tr_yama.log`.
>
> **Ai deja o versiune mai veche?** Ruleaza noul `GTA6-RO-Setup.exe` si apasa **`INSTALEAZA / ACTUALIZEAZA`** — iti actualizeaza instant traducerile selectate fara sa iti atinga salvarile.

---

## Porturi compatibile (testate)

Modul **`gta6-ro`** este compatibil cu urmatoarele porturi PC *(proiectele de porturi sunt mentionate strict informativ — nu gazduim si nu distribuim binarele sau fisierele acestora)*:

| Port PC | Versiuni & Status |
| :--- | :--- |
| **larp-more-better** | Compatibil inclusiv cu **`v0.8.1+`** (`bin\larp.exe` / `bin\larp-znver5.exe`) — detectie automata *(pe AMD RX 6000 / RDNA 2, upstream `0.8.1` are bug GPU `0x887A0006`; pentru AMD recomandam `VIctory-Bogdy` sau `VODKA`)* |
| **VIctory-Bogdy** | Compatibil cu **`v2.4+` – `v3.1.0+`** — testat si confirmat live |
| **VODKA** | Compatibil cu **`v0.7.7+` – `v0.9.0+`** — testat si confirmat live |
| **VODKA-RDNA** | Compatibil cu **`v1.4+`** — testat si confirmat live |
| **Clancy / LarpCity** | Compatibil cu **`v1.9.7+`** — testat si confirmat live |
| **MiniXS** | Compatibil cu **`2.2+`** — testat si confirmat live |
| **AmericasLauncher** *(Darner / Foxhound / Leila)* | Suport automat in `GTA6-RO-Setup.exe` (`v1.21+`) |

Statisticile generale ale porturilor pot fi urmarite pe **[PortWatch VI](https://portwatch-vi.xyz/)**.

---

## Intrebari frecvente (FAQ)

- **Imi strica fisierele jocului sau scade FPS-ul?**
  Nu. Modul nu modifica niciun fisier `.exe` sau `.rpf`, ruleaza 100% offline si nu afecteaza performanta.
- **Am ales `game_scarlett_master.exe` si imi spune ca nu e bun.**
  Acela este folderul brut al jocului. Traducerea se instaleaza in folderul **portului / launcher-ului** (`larp-more-better`, `victory-bogdy`, `VODKA`, `VODKA-RDNA`, `clancy-larp`, `Larp` sau `MiniXS`).
- **Imi apar inca texte in engleza dupa instalare. Ce fac?**
  1. Ruleaza **`Diagnoza (De ce nu merge?)`** din `GTA6-RO-Setup.exe` — verifica automat prezenta si integritatea SHA-256 a DLL-ului, fisierele TSV si `tr_yama.log`.
  2. La **VODKA / VODKA-RDNA**, deschide **VODKA Launcher -> Mods** si verifica sa fie bifat `gta6_ro.dll`.
  3. La **LarpCity**, dezactiveaza optiunea *MFG Unlocker* din meniul `F10`.
- **De ce poate aparea un avertisment SmartScreen sau o alerta euristica antivirus?**
  Proiectul este 100% **open-source** (tot codul Rust poate fi inspectat si compilat local), ruleaza complet **offline** (fara telemetrie sau acces la retea) si nu modifica fisierele jocului. Deoarece binarele nu au inca un certificat comercial de semnare digitala, iar modul intercepteaza apelul de text in memoria procesului offline (`game_scarlett_master.exe` v1.0.2.1), unele produse antivirus sau SmartScreen pot afisa avertismente de reputatie/euristica.
  - **NU dezactiva antivirusul si NU adauga excluderi generale.**
  - Verifica intotdeauna hash-ul **SHA-256** al fisierului descarcat din pagina oficiala [Releases](https://github.com/cipriansimion2584-cmyk/gta6-ro/releases/latest).
  - Daca apare o alerta pe un fisier cu SHA-256 valid, verifica numele exact in *Windows Security -> Protection history* si consulta ghidul complet de transparenta si remediere din **[SECURITY_AND_ANTIVIRUS_REMEDIATION.md](SECURITY_AND_ANTIVIRUS_REMEDIATION.md)**.
  - *Nota:* fiind un mod de memorie pentru porturi PC offline, nu il utiliza in medii online sau cu sisteme anti-cheat.
- **De ce nu au diacritice (ă, â, î, ș, ț) textele?**
  Fonturile jocului nu contin aceste caractere si ar afisa patratele goale (`[]`) in locul lor. Folosind `a, i, s, t`, textele se citesc curat in toate meniurile si subtitrarile.
- **Cum sterg modul?**
  Apasa **`Dezinstaleaza`** in `GTA6-RO-Setup.exe` (sau sterge manual `winmm.dll` / `mods\gta6_ro.dll` si `tr_yama\`). Salvarile jocului raman intacte.

---

## Sustine proiectul (Optional)

Traducerea **GTA VI in Limba Romana** (`572.131` de linii) este si ramane **100% gratuita** pentru toata lumea.
Daca iti place modul si vrei sa sustii dezvoltarea, testarea si update-urile viitoare:
- **PayPal:** https://paypal.me/5imy
- **TikTok:** https://www.tiktok.com/@cipriansimi

Multumesc tuturor celor care testeaza, raporteaza greseli si dau mai departe proiectul!

---

<details>
<summary><strong>Acoperire pe categorii (572.131 intrari)</strong></summary>

| Fisier (`tr_yama/`) | Intrari | Continut |
| :--- | :---: | :--- |
| `01_ui_prompts.tsv` | **23.952** | Meniu principal, setari, HUD, harta, sfaturi si bannere (`ELIMINAT` / `ARESTAT`) |
| `02_gameplay_messages.tsv` | **10.709** | Notificari, tutoriale, mesaje telefon (SMS), descrieri arme si vehicule |
| `03_world_articles.tsv` | **1.368** | Articole de stiri, site-uri din joc, note si documente |
| `04_missions_gameplay.tsv` | **8.134** | Obiectivele misiunilor, avertismente tactice si mini-jocuri |
| `05_world_items_social.tsv` | **34.374** | Postari social media, magazine, haine, vehicule si obiecte |
| `06_story_subtitles.tsv` | **249.710** | Subtitrarile campaniei principale si cutscene-uri |
| `07_ped_dialogue.tsv` | **243.884** | Replici pietoni, trafic, bande si dispecerat politie |
| **TOTAL** | **572.131** | **99,94% acoperire** *(restul sunt simboluri, numere si `@handles`)* |

</details>

<details>
<summary><strong>Instalare manuala (ZIP), linie de comanda si verificare log (pentru avansati)</strong></summary>

### Instalare din arhiva ZIP (`INSTALEAZA.cmd`)
Daca preferi arhiva `GTA6-RO-v*.zip` (sau esti pe Linux/Proton):
- **larp-more-better (`v0.8.1+`):** copiaza `LarpCity_MiniXS_VictoryBogdy\winmm.dll` si `tr_yama\` in `bin\` (langa `larp.exe` / `larp-znver5.exe`).
- **VIctory-Bogdy:** copiaza `LarpCity_MiniXS_VictoryBogdy\winmm.dll` si `tr_yama\` langa `victory-amd.exe` si `SDL3.dll`.
- **VODKA / VODKA-RDNA:** copiaza `VODKA_si_VODKA-RDNA\mods\gta6_ro.dll` si `tr_yama\` in `mods\`.
- **LarpCity / Clancy:** copiaza `LarpCity_MiniXS_VictoryBogdy\winmm.dll` si `tr_yama\` in `bin\` (la Clancy) sau `Larp\bin\` (la LarpCity).
- **MiniXS 2.2:** copiaza `LarpCity_MiniXS_VictoryBogdy\winmm.dll` si `tr_yama\` langa `MiniXS.exe`.

### Mod linie de comanda pentru `GTA6-RO-Setup.exe`
```powershell
.\GTA6-RO-Setup.exe --scan --out scan.txt
.\GTA6-RO-Setup.exe --install "D:\Games\victory-bogdy" --out result.txt
.\GTA6-RO-Setup.exe --install "D:\Games\victory-bogdy" --only 06_story_subtitles.tsv,04_missions_gameplay.tsv --out result.txt
.\GTA6-RO-Setup.exe --diag "D:\Games\victory-bogdy" --out diag.txt
.\GTA6-RO-Setup.exe --uninstall "D:\Games\victory-bogdy"
```

### Partajarea unei singure copii de `tr_yama\` si salvari intre porturi
- Cu scriptul PowerShell:
  ```powershell
  .\scripts\install.ps1 -Variant VODKA-RDNA -TargetDir "D:\Games\VODKA-RDNA" -JunctionSource "D:\Games\victory-bogdy\tr_yama"
  ```
- Sau prin variabila de mediu `GTA6_RO_DIR=D:\Calea\Catre\tr_yama`.

### Verificare in log
Dupa prima pornire a jocului, deschide `tr_yama\tr_yama.log` (sau apasa **Diagnoza** in `GTA6-RO-Setup.exe`). Instalarea e activa cand apar:
```text
[gta6-ro] hook installed | base=0x... size=0xb06d000 call_site=+0x3758453 trampoline=0x...
[gta6-ro] active | dir=...\tr_yama | enabled=true | safe_font=true | files=7 | entries=572131 | dump_en=false | dump_banks=false
[gta6-ro] first Romanian translation served (hash=6a1a3eea)
```

> **Versiune suportata a jocului:** `game_scarlett_master.exe` **v1.0.2.1** (Xbox Series). Loader-ul Rust este bazat pe [emretascii/gta6-tr-yama](https://github.com/emretascii/gta6-tr-yama) (licenta MIT) si nu include fisiere ale jocului.

</details>
