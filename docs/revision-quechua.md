# Revisión del README en quechua

`README.qu.md` está en quechua sureño (Cusco-Collao) y **todavía no lo ha revisado un hablante nativo**.
Esta hoja pone cada frase junto a lo que quiere decir en castellano, para que quien lo hable pueda
revisarla sin leer el resto del repositorio.

**Cómo revisar:** lea la columna en quechua. Si una frase suena mal, no se entiende o se diría de otra
forma, escriba la corrección en la tercera columna (o anótela en un
[issue](https://github.com/lefcgis/DataPe/issues), citando el número de la fila). No hace falta saber de
mapas ni de programación.

**Qué mirar sobre todo:** las filas marcadas con ★ tienen términos compuestos para este texto, que no
vienen de un diccionario. Los términos técnicos (plugin, capa, servidor, polígono, WFS, WMS) se dejaron
en castellano o inglés a propósito.

| N.º | Quechua | Lo que quiere decir | Corrección |
|---|---|---|---|
| 1 | Kay p'anqaqa Qusqu-Qullaw runasimipin qillqasqa kashan. | Esta página está escrita en quechua Cusco-Collao. | |
| 2 | Manaraqmi runasimita wawamantapacha rimaq runa kay t'ikrayta qhawarinchu. | Todavía no ha revisado esta traducción una persona que hable quechua desde la niñez. | |
| 3 | Pantasqata tarispaykiqa, ama hina kaspa, willaykuwayku. | Si encuentra un error, por favor avísenos. | |
| 4 | DataPe nisqaqa RustGIS programapaq huk plugin-mi. | DataPe es un plugin para el programa RustGIS. | |
| 5 ★ | Perú suyupi llapa runapaq kaq geoespacial willakuykunata yachanayki k'itiman apamun. | Trae a tu zona de estudio los datos geoespaciales públicos (que son para todos) del Perú. | |
| 6 | Chay willakuykunaqa Estadopa institucionninkuna GeoIDEP nisqapi churasqanku serviciokunamantan hamun. | Esos datos vienen de los servicios que las instituciones del Estado pusieron en la GeoIDEP. | |
| 7 | Imatan ruwan | Qué hace | |
| 8 ★ | Yachana k'iti | Zona de estudio | |
| 9 ★ | huk departamento (INEI-pa churasqan chiqap saywa), mapapi siq'isqayki tawa k'uchu, utaq akllasqayki polígonokuna (huk distrito, nisunman). | un departamento (el límite oficial que puso el INEI), un recuadro que dibujas en el mapa, o los polígonos que hayas elegido (un distrito, digamos). | |
| 10 | Temakuna: 19 WFS capakuna. | Temas: 19 capas WFS. | |
| 11 ★ | Yachanayki k'itillapaqmi chayamun, k'itiq saywanman hina kuchusqa. | Llegan solo para tu zona de estudio, recortadas según el límite de la zona. | |
| 12 | Qutu | Grupo | |
| 13 | Saywakuna, llaqtakunapas | Límites y poblados | |
| 14 ★ | huch'uy llaqtakuna | centros poblados | |
| 15 ★ | provinciakunaq uma llaqtankuna | capitales provinciales | |
| 16 ★ | Sallqa pacha, hallp'apas | Naturaleza y territorio | |
| 17 ★ | Waqaychasqa sallqa k'itikuna, muyuriqninkunapas | Áreas naturales protegidas y sus zonas de amortiguamiento (sus alrededores) | |
| 18 ★ | Ramsar quchakuna-uqhukuna | Humedales Ramsar (lagunas y bofedales) | |
| 19 ★ | sach'a-sach'a ayllukuna | comunidades nativas (de la selva) | |
| 20 ★ | llamp'u ecosistemakuna | ecosistemas frágiles | |
| 21 | Ñankuna | Caminos (conectividad) | |
| 22 ★ | Perú suyuq, departamentoq, ayllu-llaqtakunaq ñanninkuna | Caminos del país, del departamento y de las comunidades (red vial nacional, departamental y vecinal) | |
| 23 ★ | Ch'iqikuna | Riesgos | |
| 24 ★ | Ñawpaq pacha kuyuykuna, tupusqa pacha kuyuykuna | Sismos de tiempos antiguos y sismos medidos (históricos e instrumentales) | |
| 25 ★ | hallp'aq ch'iqinkuna | peligros geológicos (peligros de la tierra) | |
| 26 ★ | Kaqkuna | Recursos | |
| 27 | Minapaq, sach'apaq concesionkuna | Concesiones mineras y forestales | |
| 28 | huk institucionpa WMS servidorninkunata RustGIS-pa Data Sources nisqanpi waqaychan | guarda los servidores WMS de una institución en el Data Sources de RustGIS | |
| 29 ★ | 28 institucionmanta 313 servidor, llapan chiqaqchasqa | 313 servidores de 28 instituciones, todos verificados | |
| 30 | Imaynatan llamk'achina | Cómo usarlo | |
| 31 | RustGIS 0.10 utaq aswan musuqpi: … nisqata ñit'iy, hinaspa pkg/ carpetata akllay (utaq dist/ ukhupi kaq .rgplugin nisqata churay). | En RustGIS 0.10 o más nuevo: pulsa …, luego elige la carpeta pkg/ (o instala el .rgplugin que está en dist/). | |
| 32 | Chaymantaqa DataPe pestaña, DataPe panelpas rikhurinqa. | Después aparecerán la pestaña DataPe y el panel DataPe. | |
| 33 | Pluginqa castellano simipi, portugués simipipas kashan. | El plugin está en castellano y también en portugués. | |
| 34 | Manan runasimipichu rikhurin: RustGIS programaq simikunan ukhupi manaraqmi runasimi kanchu. | No aparece en quechua: entre los idiomas del programa RustGIS todavía no está el quechua. | |
| 35 | Chayraykun kay p'anqallata runasimiman t'ikrarqayku. | Por eso tradujimos al quechua solo esta página. | |
| 36 ★ | Plugin allichaq runakunapaq | Para quienes arreglan (desarrollan) el plugin | |
| 37 | GeoIDEP-pa WMS catálogonta wakmanta ñawinchan, pruebanpas | vuelve a leer el catálogo WMS de GeoIDEP y lo prueba | |
| 38 | datos/temas.csv nisqamanta plugin.json ruwan | hace plugin.json a partir de datos/temas.csv | |
| 39 | Chayta t'ikraspaqa, generar_manifiesto.py nisqata purichiy. | Al cambiarlo, haz correr generar_manifiesto.py. | |
| 40 | programaq ruwasqan; ama makiykiwan t'ikraychu. | hecho por el programa; no lo cambies a mano. | |
| 41 | portugués simiman t'ikrasqa. | traducido al portugués. | |
| 42 ★ | Pikunaq ruwasqan, licenciakunapas | Quiénes lo hicieron, y las licencias (créditos y licencias) | |
| 43 ★ | Willakuykunaqa mast'ariq institucionkunaqmi (sapa capa sutinpi siglanta apan). | Los datos son de las instituciones que los difunden (cada capa lleva su sigla en el nombre). | |
| 44 ★ | Imayna llamk'achinapaqpas sapa institucionpa kamachisqanmi kamachin. | Sobre cómo usarlos manda lo que cada institución dispone. | |
| 45 ★ | Yachana k'itiwan llamk'ay yuyayqa (k'itita chimpaqllata apamuy, hinaspa kuchuy) BrasilData nisqamantan hamun; chaytaqa Elpídio Filho ruwarqan. | La idea de trabajar por zona de estudio (traer solo lo que cruza la zona y recortarlo) viene de BrasilData; eso lo hizo Elpídio Filho. | |
