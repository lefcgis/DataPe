# DataPe

[Español](README.md) · **Português** · [Runasimi (quechua)](README.qu.md)

Plugin do [RustGIS](https://github.com/opengeos/RustGIS) que traz **dados geoespaciais públicos do Peru**
para a sua área de estudo, a partir dos serviços que as entidades registram na
[GeoIDEP](https://www.geoidep.gob.pe/catalogo-nacional-de-servicios-web).

## O que faz

1. **Área de estudo**: um departamento (limite oficial do INEI), um retângulo que você desenha no mapa,
   ou os polígonos que estiverem selecionados (por exemplo, um distrito).
2. **Temas**: 19 camadas WFS que chegam **só para a sua área** e recortadas pelo seu contorno:

   | Grupo | Temas (entidade) |
   |---|---|
   | Limites e povoados | Departamentos, províncias, distritos e centros povoados (INEI); capitais provinciais (IGN) |
   | Natureza e território | Áreas naturais protegidas e zonas de amortecimento (SERNANP); áreas úmidas Ramsar, ecossistemas e comunidades nativas (MINAM); ecossistemas frágeis (SERFOR) |
   | Conectividade | Rede viária nacional, departamental e vicinal (MTC) |
   | Riscos | Sismos históricos e instrumentais (IGP); perigos geológicos (INGEMMET) |
   | Recursos | Concessões minerárias (MINAM) e florestais (SERFOR) |

3. **Servidores GeoIDEP**: salva em *Data Sources* os servidores WMS de uma entidade
   (313 servidores verificados de 28 entidades: SENAMHI, OEFA, IGN, IGP, MINAM, INEI…).

## Como usar

No RustGIS 0.10 ou posterior: **Plugins › Plugin Manager › Settings › Add Plugin Folder…** e escolha a pasta `pkg/`
(ou instale o `.rgplugin` de `dist/`). Aparecem a aba **DataPe** na faixa de opções e o painel **DataPe**.

Com o RustGIS em português (*Settings › Language*), o DataPe aparece em português: faixa de opções, painel,
ajudas e mensagens. Os nomes das camadas no mapa ficam em espanhol.

## Desenvolvimento

```sh
rustup target add wasm32-unknown-unknown
./scripts/empaquetar.sh                 # testes + compilação + dist/datape-<versão>.rgplugin
python3 scripts/actualizar_servidores.py  # lê e testa de novo o catálogo WMS da GeoIDEP
python3 scripts/generar_manifiesto.py     # plugin.json a partir de datos/temas.csv
```

- `datos/temas.csv`: os temas (serviço WFS, camada, cor). Depois de alterá-lo, rode `generar_manifiesto.py`.
- `datos/servidores.csv`: gerado; não editar à mão.
- `datos/i18n/pt.json`: esta tradução (texto em espanhol → texto em português). Para outro idioma do RustGIS,
  copie o arquivo com o código do idioma (por exemplo `fr.json`), traduza os valores e rode `empaquetar.sh`.

## Créditos e licenças

- Código: MIT © 2026 Luis Ferrer.
- Os dados são das entidades que os publicam (cada camada leva sua sigla no nome); suas condições
  de uso são as de cada entidade.
- A ideia de trabalhar por área de estudo (trazer só o que cruza a área e recortá-lo) é inspirada no
  [BrasilData](https://github.com/elpidioassinaturas/BrasilData), de Elpídio Filho (MIT).
