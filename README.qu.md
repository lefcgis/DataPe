# DataPe

[Español](README.md) · [Português](README.pt.md) · **Runasimi (quechua)**

> **Willakuy.** Kay p'anqaqa Qusqu-Qullaw runasimipin qillqasqa kashan. Manaraqmi runasimita wawamantapacha
> rimaq runa kay t'ikrayta qhawarinchu. Pantasqata tarispaykiqa, ama hina kaspa, willaykuwayku
> ([issue](https://github.com/lefcgis/DataPe/issues) nisqapi).
>
> Qhawarinapaq raphi (*hoja de revisión*): [docs/revision-quechua.md](docs/revision-quechua.md).
>
> *Aviso: esta página está en quechua sureño (Cusco-Collao) y todavía no la ha revisado un hablante nativo.
> Los términos técnicos se dejan en castellano o inglés cuando no tienen una forma asentada en quechua.*

DataPe nisqaqa [RustGIS](https://github.com/opengeos/RustGIS) programapaq huk *plugin*-mi. **Perú suyupi
llapa runapaq kaq geoespacial willakuykunata** yachanayki k'itiman apamun. Chay willakuykunaqa Estadopa
institucionninkuna [GeoIDEP](https://www.geoidep.gob.pe/catalogo-nacional-de-servicios-web) nisqapi
churasqanku serviciokunamantan hamun.

## Imatan ruwan

1. **Yachana k'iti** (*zona de estudio*): huk departamento (INEI-pa churasqan chiqap saywa), mapapi
   siq'isqayki tawa k'uchu, utaq akllasqayki *polígono*kuna (huk distrito, nisunman).
2. **Temakuna**: 19 WFS *capa*kuna. **Yachanayki k'itillapaqmi** chayamun, k'itiq saywanman hina kuchusqa:

   | Qutu | Temakuna (institución) |
   |---|---|
   | Saywakuna, llaqtakunapas | Departamentokuna, provinciakuna, distritokuna, huch'uy llaqtakuna (*centros poblados*) (INEI); provinciakunaq uma llaqtankuna (IGN) |
   | Sallqa pacha, hallp'apas | Waqaychasqa sallqa k'itikuna (*áreas naturales protegidas*), muyuriqninkunapas (*zonas de amortiguamiento*) (SERNANP); Ramsar quchakuna-uqhukuna (*humedales*), *ecosistema*kuna, sach'a-sach'a ayllukuna (*comunidades nativas*) (MINAM); llamp'u *ecosistema*kuna (*ecosistemas frágiles*) (SERFOR) |
   | Ñankuna | Perú suyuq, departamentoq, ayllu-llaqtakunaq ñanninkuna (*red vial nacional, departamental y vecinal*) (MTC) |
   | Ch'iqikuna (*riesgos*) | Ñawpaq pacha kuyuykuna, tupusqa pacha kuyuykuna (*sismos históricos e instrumentales*) (IGP); hallp'aq ch'iqinkuna (*peligros geológicos*) (INGEMMET) |
   | Kaqkuna (*recursos*) | Minapaq, sach'apaq *concesión*kuna (MINAM, SERFOR) |

3. **GeoIDEP servidorkuna**: huk institucionpa WMS servidorninkunata RustGIS-pa *Data Sources* nisqanpi
   waqaychan (28 institucionmanta 313 servidor, llapan chiqaqchasqa: SENAMHI, OEFA, IGN, IGP, MINAM, INEI…).

## Imaynatan llamk'achina

RustGIS 0.10 utaq aswan musuqpi: **Plugins › Plugin Manager › Settings › Add Plugin Folder…** nisqata ñit'iy,
hinaspa `pkg/` carpetata akllay (utaq `dist/` ukhupi kaq `.rgplugin` nisqata churay). Chaymantaqa **DataPe**
pestaña, **DataPe** panelpas rikhurinqa.

**Simikunamanta.** Pluginqa castellano simipi, portugués simipipas kashan. Manan runasimipichu rikhurin:
RustGIS programaq simikunan ukhupi manaraqmi runasimi kanchu. Chayraykun kay p'anqallata runasimiman
t'ikrarqayku.

## Plugin allichaq runakunapaq

```sh
rustup target add wasm32-unknown-unknown
./scripts/empaquetar.sh                 # pruebas + compilación + dist/datape-<versión>.rgplugin
python3 scripts/actualizar_servidores.py  # GeoIDEP-pa WMS catálogonta wakmanta ñawinchan, pruebanpas
python3 scripts/generar_manifiesto.py     # datos/temas.csv nisqamanta plugin.json ruwan
```

- `datos/temas.csv`: temakuna (WFS servicio, capa, llimp'i). Chayta t'ikraspaqa, `generar_manifiesto.py` nisqata purichiy.
- `datos/servidores.csv`: programaq ruwasqan; ama makiykiwan t'ikraychu.
- `datos/i18n/pt.json`: portugués simiman t'ikrasqa.

## Pikunaq ruwasqan, licenciakunapas

- Código: MIT © 2026 Luis Ferrer.
- Willakuykunaqa mast'ariq institucionkunaqmi (sapa capa sutinpi siglanta apan). Imayna llamk'achinapaqpas
  sapa institucionpa kamachisqanmi kamachin.
- Yachana k'itiwan llamk'ay yuyayqa (k'itita chimpaqllata apamuy, hinaspa kuchuy)
  [BrasilData](https://github.com/elpidioassinaturas/BrasilData) nisqamantan hamun; chaytaqa Elpídio Filho
  ruwarqan (MIT).
