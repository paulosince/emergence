# Interface Rust · vista ampla

A interface preserva os controles das visualizações V18–V20. Na visualização V20 do atlas, o zoom para fora revela Adam e uma sala de referência. Em Ajustes há também o atalho **Sala e Adam**.

- A pose de referência tem antebraços voltados para a frente para manter dedos acima do piso. É uma alteração deliberada da pose histórica; não implementa articulações ou física.
- A casca estática é exportada diretamente de `AdamCasca` em Rust para [adam-casca.json](adam-casca.json). O CI compara a exportação a este arquivo.
- A cabeça e os pavilhões do atlas histórico são preservados; a cabeça em caixa do modelo Rust não é desenhada como uma segunda cabeça. Olhos, pescoço e demais partes são contornos das formas exportadas pelo Rust. A casca é alinhada visualmente ao atlas histórico para navegação. Esse alinhamento **não demonstra correspondência anatômica** entre os dois modelos nem que o atlas seja resultado do novo motor.
- Sala de 3 × 2,5 × 2,5 m e janela usam medidas da referência histórica. Posições horizontais das fontes acústicas são as do atlas V18/V19. Tamanho das caixas, suportes e distribuição dos objetos são **ilustrativos**; não são estados de uma simulação Rust nem configuram uma experiência auditiva.
- A cena é observacional. Não altera coordenadas do motor, não simula física, sensores, som ou atividade constitutiva. Adam continua casca estática.
- As partes só aparecem progressivamente com o afastamento, para não cobrir a cóclea e o Sdom ao inspecionar perto.
- Se o renderizador 3D falhar, a vista alternativa histórica permanece; ela não inventa uma sala.

Exportação: `cargo run --quiet --example exportar_adam` dentro de `backend/core`, executada pela CI em nuvem. Mudanças na casca exigem atualizar o JSON de visualização e passar a comparação.

**Adam** enquadra a carenagem ilustrativa. A silhueta externa, acabamentos e iluminação são escolhas de apresentação, sem efeito na ocupação ou nas medidas do core. **Vista técnica** alterna para os contornos exportados e a cabeça histórica. Ao aproximar a câmera, o atlas volta a ficar acessível.

Na carenagem, a cabeça ampliada, a postura dos braços, o visor, as lentes, as sobrancelhas e o reator são escolhas visuais. As medidas de referência pertencem à vista técnica. As lentes e o reator não implementam sensores ou energia.

O perfil ilustrativo usa apenas o apoio dianteiro, recolhido sob o casco. A vista técnica conserva os dois apoios da geometria Rust. O visor usa uma textura curva e o peito tem uma cavidade para o reator.

A opacidade da cabeça varia suavemente entre 145 e 475 mm do centro visual da cabeça. O visor perde opacidade primeiro. O acabamento das regiões mistura 56% da normal da face à normal suave, sem mover os vértices do atlas.

Na apresentação, as regiões externas são ajustadas em conjunto à cabeça. O vértice mais externo chega a 97,5% do raio elipsoidal. Essa fração não indica volume ocupado. A vista técnica e a inspeção próxima restauram as coordenadas dessas regiões. A régua só aparece sem ampliação. Os microfones visuais ficam nas tampas laterais. As coordenadas dos registros, os feixes, o core e a escala de inspeção das unidades permanecem históricos. O enquadramento de ouvido é manual.
