# GTA VI in Limba Romana (PC)

Traducere completa in limba romana pentru **Grand Theft Auto VI (PC)** — **572.131 de texte** (subtitrari, misiuni, meniuri, harta, telefon/SMS, social media si replici pietoni), fara sa modifice fisierele originale ale jocului.

> **Live-uri, update-uri si ajutor la instalare:** [TikTok @cipriansimi](https://www.tiktok.com/@cipriansimi)  
> **100% Gratuit.** Da o bere rece autorului pentru cele 572.131 de replici traduse 🍺: [PayPal (paypal.me/5imy)](https://paypal.me/5imy)

---

## Descarcare (1 singur fisier)

> ### [DESCARCA GTA6-RO-Setup.exe (Ultima versiune)](https://github.com/cipriansimion2584-cmyk/gta6-ro/releases/latest)
>
> **IMPORTANT — de unde descarci corect:**
> 1. Intra pe linkul de mai sus, mergi jos la **Assets** si descarca **`GTA6-RO-Setup.exe`** *(nu trebuie dezarhivat)*.
> 2. **NU** apasa sus pe butonul verde `<> Code -> Download ZIP` *(acela contine doar codul sursa, fara instalator)*.

---

## Instalare in 3 pasi simpli (10 secunde)

1. **Inchide jocul si launcherul** (daca sunt deschise), apoi da dublu click pe **`GTA6-RO-Setup.exe`**.
   - *Daca Windows afiseaza fereastra albastra „Windows protected your PC” (SmartScreen): apasa **More info** -> **Run anyway**. Apare doar pentru ca aplicatia este gratuita/open-source si nu are certificat comercial platit.*
2. **Alege portul** din lista de sus (instalatorul gaseste automat porturile din PC, inclusiv din scurtaturile de pe Desktop / Start Menu).
   - *Daca nu apare automat, apasa **Alege manual (.exe)...** si selecteaza executabilul portului (ex: `vodka.exe`, `vodka-continued.exe`, `victory-amd.exe`, `Aura Launcher.exe`, `PLAY.cmd`, `larp-launcher.exe`) — **NU** `game_scarlett_master.exe`!*
3. **Lasa bifate toate traducerile** *(sau apasa **Doar Poveste** daca vrei meniurile in engleza)* si apasa **`INSTALEAZA / ACTUALIZEAZA`**.
   - *Ai mai multe porturi instalate? Poti folosi direct **`Instaleaza / Actualizeaza in TOATE`**.*
   - Cand vezi mesajul **`GATA — GTA VI in Limba Romana` (`100%`)**, inchide instalatorul si porneste jocul normal!

> **Update de la o versiune mai veche?** Ruleaza noul `GTA6-RO-Setup.exe` si apasa **`INSTALEAZA / ACTUALIZEAZA`**. Salvarile raman neatinse, iar pe **VIctory-Bogdy (`V2.7+`)** instalatorul curata automat vechiul `winmm.dll` si muta modul curat in `mods\gta6_ro.dll`.

---

## Porturi compatibile

Modul **`gta6-ro`** nu gazduieste si nu distribuie fisiere ale porturilor. Instalatorul alege automat metoda cea mai sigura pentru fiecare port:

| Port PC | Metoda automata (`v1.36`) | Status |
| :--- | :--- | :--- |
| **VODKA** (`v0.7.7+ – v0.9.2+`) & **VODKA-RDNA** | `mods\gta6_ro.dll` + `mods\tr_yama\` *(suporta si `modsDir` custom)* | Testat & confirmat live |
| **[VODKA Continued](https://git.gtahub.st/ClemEsBot1/vodka-continued)** (`v1.0.2+`) | `mods\gta6_ro.dll` + `mods\tr_yama\` *(detectie automata `vodka-continued.exe` & `modsDir`)* | Compatibil nativ |
| **VIctory-Bogdy** (`v2.7+ – v3.1.0+`) | `mods\gta6_ro.dll` + `mods\tr_yama\` *(migrare automata de pe `winmm.dll`)* | Testat & confirmat live |
| **AURA** (`v1.0.x – v1.1.6+`) | `mods\gta6_ro.dll` + `mods\tr_yama\` *(compatibil `Aura Launcher.exe` & `aura.cmd`)* | Suportat nativ |
| **VIctory-Bogdy** (`v2.4` / build vechi fara `mods\`) | `winmm.dll` + `tr_yama\` in folderul portului | Compatibil |
| **larp-more-better** (`v0.8.1+`) | `bin\winmm.dll` + `bin\tr_yama\` *(nota AMD RX 6000: upstream `0.8.1` are bug GPU `0x887A0006`)* | Compatibil |
| **Clancy / LarpCity / MiniXS / AmericasLauncher** | `winmm.dll` + `tr_yama\` in folderul executabilului portului | Compatibil |

Statisticile generale ale porturilor pot fi urmarite pe [PortWatch VI](https://portwatch-vi.xyz/).

---

## Intrebari frecvente (FAQ)

- **Imi strica salvarile sau scade FPS-ul?**  
  Nu. Modul nu modifica fisierele jocului, ruleaza 100% offline si nu atinge `saves`, `cache` sau `settings.ini`.

- **Am ales `game_scarlett_master.exe` si imi spune ca folderul nu e bun.**  
  Acela este folderul cu fisierele brute ale jocului. Trebuie sa alegi folderul **portului / launcherului** (`VODKA`, `VODKA-RDNA`, `victory-bogdy`, `larp-more-better`, etc.).

- **Jocul porneste tot in engleza sau da eroare la instalare. Ce fac?**
  1. Deschide `GTA6-RO-Setup.exe`, selecteaza portul si apasa **`Diagnoza (De ce nu merge?)`** — iti spune exact ce lipseste sau ce proces ruleaza inca in fundal.
  2. La **VODKA / VODKA-RDNA**: verifica in *VODKA Launcher* sa **nu** fie bifat `Disable Native Mods`.
  3. La **LarpCity**: dezactiveaza `MFG Unlocker` din tasta `F10` cand folosesti `winmm.dll`.

- **De ce nu au diacritice (ă, â, î, ș, ț) textele?**  
  Fonturile jocului nu contin aceste caractere si ar afisa patratele (`[]`). Folosind `a, i, s, t`, toate meniurile si subtitrarile se citesc curat.

- **Cum verific siguranta / antivirusul sau cum dezinstalez?**  
  - Pentru dezinstalare rapida apasa **`Dezinstaleaza`** in `GTA6-RO-Setup.exe` (salvarile raman intacte).
  - Codul sursa Rust este deschis, ruleaza complet offline si toate paginile de Release includ hash-urile **SHA-256**. Detalii complete despre SmartScreen si fals-pozitive: [SECURITY_AND_ANTIVIRUS_REMEDIATION.md](SECURITY_AND_ANTIVIRUS_REMEDIATION.md). *(Destinat exclusiv porturilor PC offline; nu se utilizeaza in medii online / anti-cheat.)*

---

## Sustine proiectul (Optional)

**100% gratuit, fara reclame.** Daca te distrezi in Vice City in romana si vrei sa faci cinste cu **o bere**, ne vedem pe:
- **Fa cinste cu o bere (PayPal):** https://paypal.me/5imy
- **TikTok:** https://www.tiktok.com/@cipriansimi

---

<details>
<summary><strong>Acoperire pe categorii (572.131 intrari)</strong></summary>

| Fisier (`tr_yama/`) | Intrari | Continut |
| :--- | :---: | :--- |
| `01_ui_prompts.tsv` | **23.952** | Meniu principal, setari, HUD, harta, sfaturi si bannere (`AI PIERDUT` / `AREST`) |
| `02_gameplay_messages.tsv` | **10.709** | Notificari, tutoriale, mesaje telefon (SMS), descrieri arme si vehicule |
| `03_world_articles.tsv` | **1.368** | Articole de stiri, site-uri din joc, note si documente |
| `04_missions_gameplay.tsv` | **8.134** | Obiectivele misiunilor, avertismente tactice si mini-jocuri |
| `05_world_items_social.tsv` | **34.374** | Postari social media, magazine, haine, vehicule si obiecte |
| `06_story_subtitles.tsv` | **249.710** | Subtitrarile campaniei principale si cutscene-uri |
| `07_ped_dialogue.tsv` | **243.884** | Replici pietoni, trafic, bande si dispecerat politie |
| **TOTAL** | **572.131** | **99,94% acoperire** *(restul sunt simboluri, numere si `@handles`)* |

</details>

<details>
<summary><strong>Pentru avansati: instalare manuala (ZIP), CLI si verificare log</strong></summary>

### Instalare manuala din `GTA6-RO-v*.zip` (`INSTALEAZA.cmd`)
Poti rula `INSTALEAZA.cmd` sau `scripts/install.ps1` (care detecteaza automat portul) ori copia manual:
- **VODKA / VODKA-RDNA / [VODKA Continued](https://git.gtahub.st/ClemEsBot1/vodka-continued):** copiaza `VODKA_si_VODKA-RDNA\mods\gta6_ro.dll` + folderul `tr_yama\` in `mods\` *(si asigura-te ca `Disable Native Mods` e oprit)*.
- **AURA (`v1.0.x – v1.1.6+`):** copiaza `VODKA_si_VODKA-RDNA\mods\gta6_ro.dll` + folderul `tr_yama\` in `mods\` *(in folderul unde ai `Aura Launcher.exe` / `aura.cmd` — NU pune `winmm.dll` in `engine\`)*.
- **VIctory-Bogdy (`V2.7+ / V3.x` cu `mods\`):** copiaza `VODKA_si_VODKA-RDNA\mods\gta6_ro.dll` + folderul `tr_yama\` in `mods\` *(si sterge eventualul `winmm.dll` vechi din radacina)*.
- **VIctory-Bogdy (build vechi fara `mods\`):** copiaza `LarpCity_MiniXS_VictoryBogdy\winmm.dll` + `tr_yama\` langa `victory-amd.exe`.
- **larp-more-better (`v0.8.1+`):** copiaza `LarpCity_MiniXS_VictoryBogdy\winmm.dll` + `tr_yama\` in `bin\` (langa `larp.exe` / `larp-znver5.exe`).
- **LarpCity / Clancy / MiniXS:** copiaza `LarpCity_MiniXS_VictoryBogdy\winmm.dll` + `tr_yama\` in `bin\` / `Larp\bin\` / langa `MiniXS.exe`.

### Mod linie de comanda pentru `GTA6-RO-Setup.exe`
```powershell
.\GTA6-RO-Setup.exe --scan --out scan.txt
.\GTA6-RO-Setup.exe --install "D:\Games\VODKA" --out result.txt
.\GTA6-RO-Setup.exe --install "D:\Games\victory-bogdy-new" --only 06_story_subtitles.tsv,04_missions_gameplay.tsv --out result.txt
.\GTA6-RO-Setup.exe --diag "D:\Games\VODKA" --out diag.txt
.\GTA6-RO-Setup.exe --uninstall "D:\Games\VODKA"
```

### Partajarea unui singur folder `tr_yama\` intre mai multe porturi
- Cu scriptul PowerShell:
  ```powershell
  .\scripts\install.ps1 -TargetDir "D:\Games\VODKA-RDNA" -JunctionSource "D:\Games\VODKA\mods\tr_yama"
  ```
- Sau prin variabila de mediu `GTA6_RO_DIR=D:\Calea\Catre\tr_yama`.

### Verificare in log
Dupa prima pornire a jocului, deschide `mods\tr_yama\tr_yama.log` (pentru VODKA / VIctory-Bogdy V2.7+) sau `tr_yama\tr_yama.log`:
```text
[gta6-tr-yama] hook installed | base=0x... size=0xb06d000 call_site=+0x3758453 trampoline=0x...
[gta6-ro] active | dir=...\tr_yama | enabled=true | safe_font=true | files=7 | entries=572131 | dump_en=false | dump_banks=false
[gta6-ro] first Romanian translation served (hash=6a1a3eea)
```

> **Versiune suportata a jocului:** `game_scarlett_master.exe` **v1.0.2.1** (Xbox Series). Loader-ul Rust este bazat pe [emretascii/gta6-tr-yama](https://github.com/emretascii/gta6-tr-yama) (licenta MIT) si nu include fisiere ale jocului.

</details>
