//! Sdom de Adam. A bancada instrumental não constitui autonomamente unidades.
pub mod integracao;
pub mod parametros;
pub mod ensaio;

/// Geometria autoritativa da Ustr (S-81–83).
pub mod ustr_geometria;

/// Estado local de encaminhamento sem recirculação (S-84).
pub mod ustr_encaminhamento;

/// S-85: busca conservadora de pares territoriais, sem criar ligações.
pub mod ustr_rede;

/// S-99: candidatos de semeadura e predicado radial conservador; não nasce Ustr.
pub mod ustr_semeadura;

/// S-101: certificado candidato dos 14 prolongamentos; não autoriza ligação.
pub mod ustr_prolongamentos;

/// S102: testemunhos discretos candidatos, sem escolher política de interface.
pub mod ustr_contato_voxel;

/// S103: classificação geométrica integral de centros candidatos (não ocupação real).
pub mod ustr_ocupacao;

/// S104: rede material candidata e consulta de testemunhos, sem registrar enlace.
pub mod ustr_material_rede;

/// S106: registro explícito de enlaces no modelo candidato estático.
pub mod ustr_enlaces_candidatos;

/// S109: contrato temporal candidato para comprimento efetivo em pm.
pub mod ustr_tempo;

/// S111: guarda de demanda/lacuna, sem criar Ustr.
pub mod ustr_lacuna;

/// S112: forma candidata com prolongamentos livres e rearranjo identificado.
pub mod ustr_morfologia;

/// S113: consulta material de formas candidatas gerais e conflitos explícitos.
pub mod ustr_mapa_formas;

/// S114: topologia de soma-estação, prolongamento-trilho e junção material.
pub mod ustr_trilhos;

/// S115: continuidade material candidata dos trilhos, sem contar passos como comprimento.
pub mod ustr_trilho_material;

/// S116: consulta candidata de território inicial, não matéria/propagação.
pub mod ustr_territorio_inicial;

/// S117: percurso candidato de sinal no relógio comum, estações e trilhos.
pub mod ustr_transporte_candidato;

/// S118: ownership candidato de Uints, separado de ocupação e nascimento.
pub mod ustr_ownership;

/// S119: contrato de liberação exterior separado de transporte material.
pub mod ustr_dispersao;

/// S120: volume de Uint candidato contra matéria Ustr, sem ownership implícito.
pub mod ustr_volume_uint;

/// S121: registro material candidato de somas Uint sem PCRT implícito.
pub mod uint_material_candidato;

/// S122: integração candidata entre registro material e ownership, sem gatilho PCRT.
pub mod uint_constituicao_candidata;

/// S124: estado local de integração vinculado à constituição candidata, sem relógio próprio.
pub mod uint_estado_candidato;

/// S125: geometria candidata de Upro e espessura em raio² exato.
pub mod upro_geometria;

/// S126: atraso candidato da trajetória geométrica Upro, sem float.
pub mod upro_tempo;

/// S127: consulta material candidata da Upro, com origem/ramo/trecho separados.
pub mod upro_mapa_candidato;

/// S128: consulta unificada das formas materiais candidatas, com domínio físico.
pub mod ocupacao_candidata;

/// S129: prazos e velocidades de crescimento, distintos da condução Upro.
pub mod upro_crescimento_tempo;

/// S130: motor candidato com agenda comum para Ustrs e dinâmica das Uints.
pub mod motor_candidato;

/// S144: volume auditivo candidato e orientação R, sem criar unidades.
pub mod nucleo_coclear;

/// S146: relações temporais RIL de grupos locais; sem seleção de Uint.
pub mod ril_temporal;

/// S147: saídas potenciais organizadas tonotopicamente.
pub mod portas_ril;

/// S148–S149: carta física candidata RIL, regiões sem Uints pré-instaladas.
pub mod ril_campo;

/// S150: configuração física RIL inscrita.
pub mod ril_configuracao;
/// S151: semeadura candidata de suporte Ustr no volume físico.
pub mod sementes_ril;

/// S152: saídas potenciais individuais no corredor Cpro.
pub mod saidas_upro_cpro;

/// S153: relógios separados de crescimento Cpro e condução Upro.
pub mod crescimento_guiado_cpro;

/// S154: prova conservadora de separação dos volumes Upro.
pub mod separacao_upro;

/// S155: linhas centrais candidatas dos corredores RIL e sua separação.
pub mod corredores_ril;

/// S156: geometria inicial candidata Ustr consultável em vizinhança local.
pub mod malha_inicial_ril;

/// S158: testemunhos de trilhos em vizinhanças reais do catálogo RIL.
pub mod malha_contatos_ril;

/// S160: guias individuais distais condicionadas à inclinação e à separação.
pub mod upro_distal_ril;

/// S162: auditoria da hipótese de fan individual reto.
pub mod fan_individual_ril;

/// S171: encontro causal com a ponta móvel da Upro guiada, sem efeito automático.
pub mod cpro_estado_candidato;

/// S173: consulta local de volume material de Uint na malha RIL.
pub mod malha_volume_ril;

/// S175: hardware estático de guias e relógios Cpro candidatos.
pub mod cpro_hardware_candidato;

/// S177: primeira fronteira geométrica após saída da Cpro.
pub mod aproximacao_nucleo_ril;

/// S179: relógio da aproximação pós-Cpro e encontro com ponta discreta.
pub mod aproximacao_tempo;

/// S182: marcos e incidências da aproximação na bancada vazia.
pub mod aproximacao_agenda_candidata;

/// S185: faces receptoras SPP/SPI na malha material candidata RIL.
pub mod malha_receptores_ril;

/// S187: snapshot estático da malha regional e contatos materiais completos.
pub mod malha_snapshot_ril;

/// S188: guarda de crescimento local da Upro contra matéria Ustr.
pub mod upro_crescimento_local_ril;

/// S189: continuidade de toda superfície receptora ao centro do soma.
pub mod ustr_captacao_material;

/// S190: testemunhos de receptores no soma e nos prolongamentos.
pub mod ustr_superficie_ril;

/// S191: caminho extracelular candidato certificado por matéria explícita.
pub mod acesso_extracelular_ril;

/// S194: trilhos regionais consultados do snapshot persistido.
pub mod ustr_plano_regional;

/// S196: consultas físicas usando os centros e formas congelados.
pub mod malha_snapshot_indice;

/// S200: consulta material dos segmentos de Upro efetivos.
pub mod upro_material_dinamico;

/// S201: relógio cumulativo de avanço local efetivamente guardado.
pub mod upro_avanco_tempo;

/// S202: primeiro voxel impeditivo em aproximação axial.
pub mod upro_barreira_axial;

/// S203: menor desvio angular permissivo e desempate reprodutível.
pub mod upro_direcao_local;

/// S204: conflito material de prefixos simultâneos no relógio comum.
pub mod upro_conflito_tempo;

/// S207: controle de estímulo real após crescimento e captação candidata.
#[cfg(test)] mod controle_estimulacao_8h;

/// S208: onda candidata por trilhos estáticos, efeitos preservados.
pub mod ustr_onda_trilhos;

/// S210: owner do centro e volume material de proposta Uint.
pub mod uint_volume_regional;

/// S212: batching do contorno por testemunhas materiais persistentes.
pub mod upro_bloco_contorno;

/// S218: busca comprovada de volume livre perto da mediadora.
pub mod uint_posicao_local;

/// S220: constituição Uint regional condicionada a demanda e volume.
pub mod uint_constituicao_regional;

/// S225: índice prospectivo e matéria causal dos prefixos em crescimento.
pub mod upro_avancos_ativos;

/// S227: crescimento primário regional por agenda e prefixos causais.
pub mod crescimento_regional_candidato;

/// S232: disco terminal Ustr em voxels materiais e faces expostas.
pub mod ustr_disco_terminal;

/// S235: testemunho de acesso extracelular no tempo de crescimento.
pub mod acesso_extracelular_temporal;

/// S237: busca inteira de receptores a partir do disco emissor.
pub mod captacao_disco_ril;

/// S299: tateamento angular candidato, depende de prova de corpo inteiro.
pub mod upro_tateamento;

/// S300: setores curvos de volume inteiro em planos 3D racionais.
pub mod upro_setor_curvo;

/// S301: referência de arcos de comprimento exato, somente certificação.
#[cfg(feature="certificacao-numerica")] pub mod upro_arco_certificado;

/// S304: guarda material do arco, referência certificada.
#[cfg(feature="certificacao-numerica")] pub mod upro_guarda_curva;

/// S305: pose analítica refinável por trajetória, referência certificada.
#[cfg(feature="certificacao-numerica")] pub mod upro_pose_curva;

/// S307: arcos candidatos no relógio comum e prefixos de matéria.
#[cfg(feature="certificacao-numerica")] pub mod upro_arco_universo;

/// S309: reta na tangente curva e prefixo material temporal.
#[cfg(feature="certificacao-numerica")] pub mod upro_reta_pose;
#[cfg(feature="certificacao-numerica")] pub mod upro_peca_universo;
#[cfg(feature="certificacao-numerica")] pub mod upro_lote_curvo;
#[cfg(feature="certificacao-numerica")] pub mod upro_busca_face_curva;

/// S311: referência de encontro com disco de comprimento móvel.
#[cfg(feature="certificacao-numerica")] pub mod upro_encontro_curvo;
