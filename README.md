# AGI Material Studio · v0.1.0

**Baseline local de desenvolvimento — candidata a validação**, independente do Google Flow. Windows primeiro, macOS futuramente. React + TypeScript + Vite + Tailwind + Zustand + Three.js; Tauri 2; Rust + Rayon + image. Não é uma release compilada nem uma promessa de qualidade AAA.

## Começar no Windows (PowerShell)

1. Instale Node.js 22 LTS, Rust stable via rustup e Visual Studio Build Tools com **Desktop development with C++**, Windows SDK e WebView2. A engine AGI já usa MSVC, mas confira os pré-requisitos do Tauri: https://v2.tauri.app/start/prerequisites/.
2. Extraia o ZIP numa pasta independente da AGI Engine. Abra um terminal na raiz do projeto.

```powershell
rustup default stable
node --version
cargo --version
npm install
npm test
cargo test -p agi-material-core
npm run build
cargo check -p agi-material-studio
npm run tauri dev
```

`npm run dev` isolado só apresenta a interface web: o processamento exige o host Tauri. O primeiro build baixa dependências. Lockfiles deverão ser gerados e versionados após a primeira instalação bem-sucedida. Não foi gerado instalador nesta entrega; `bundle.active` está desativado até validar o executável.

## Nano Banana 2.1: chave opcional

Crie sua própria chave em https://aistudio.google.com/apikey e habilite faturamento caso necessário. A chave não é necessária para nenhuma operação offline. Na interface, seção **Credencial Gemini**, cole a chave e clique Aplicar. Ela fica em memória no processo Rust durante a sessão. Campo de entrada é limpo depois da aplicação; sem localStorage, sem arquivo de chave, sem incluir em presets ou manifestos. A aplicação não grava credenciais em disco. Uma opção alternativa é definir `GEMINI_API_KEY` no ambiente da sessão do terminal antes de iniciar o Tauri. Se usar variável de ambiente, ela é fallback; limpar a chave da interface não remove a variável externa. Não cole sua chave em chat, issues, README ou Git.

Selecione a origem Nano Banana · API, modelo `gemini-nano-banana-2.1`, categoria e prompt. O botão Gerar exige confirmação explícita de pedido potencialmente pago. A chave viaja no header HTTPS `x-goog-api-key` exclusivamente para `generativelanguage.googleapis.com`. O backend utiliza Interactions REST (`/v1beta/interactions`, revisão `2026-05-20`) com imagem quadrada, tamanho 1K/2K/4K e sem ferramentas de busca. Modelo selecionável por allowlist, sem retry ou fallback silencioso. O provedor está implementado, mas **não foi chamado nesta entrega**; o contrato real precisa ser validado com sua chave e uma única geração autorizada. A API está sujeita às políticas e cotas do Google, inclusive fora do Flow.

Docs: https://ai.google.dev/gemini-api/docs/image-generation ; https://ai.google.dev/gemini-api/docs/pricing .

## Primeiro teste — sem API

1. Abra o app, mantenha Procedural → Metal polido espelhado; 1K, displacement 0 mm.
2. Clique Gerar material PBR. Observe PBR completo, Estúdio neutro, Albedo puro e Inspector.
3. Exporte pacote ZIP. Esperado: albedo RGB230, normal RGB128/128/255, roughness13, metallic255, AO255, height uint16=32768; todos constantes. Correlação indefinida. PNG height com IHDR grayscale 16 bit.
4. Faça os testes de pigmentação plana e máscara de oxidação. Não acionam nenhum serviço remoto.
5. Importe um albedo quadrado de seus materiais antigos e ajuste a geometria. Reprocessar utiliza os bytes de origem armazenados no Rust, não a imagem já processada; não chama a API.
6. Só após os gates locais, teste uma imagem Nano Banana com sua autorização.

## Estrutura

- `crates/material-core`: contratos, pipeline CPU, sintéticos, codificação PNG, métricas reais e ZIP; sem Tauri ou rede.
- `src-tauri`: IPC, provedor Gemini opcional, credencial em memória, armazenamento do material ativo e exportação.
- `src`: workbench React, presets, visualizador, IBL procedural PMREM, tiling e inspeção.
- `presets`: exemplos de calibração importáveis.
- `reference/flow`: duas exportações originais, preservadas sem alteração; não são módulos compilados. As assinaturas divergentes não permitem port direto confiável.
- `docs`: decisões, limitações e protocolo de validação.

## Limitações explícitas

- Height de foto, oxidação e AO são **heurísticas**, não medidas físicas. Modo plano bloqueia relevo falso. Não há classificação semântica, editor de máscaras, IA local, wgpu, SQLite ou DDS nesta versão. Roughness é uma estimativa simples; oxidação usa uma máscara cromática conservadora ativada por slider, sem cobertura quantitativa garantida. Alguns parâmetros históricos (aging, dirt, wear, imperfections, chromaticVar, detailScale) são mantidos para compatibilidade e não alteram o core atualmente.
- O height usa referência 0.5 e amplitude nominal em mm; o intervalo efetivamente ocupado pode ser menor. Normais usam Sobel com espaçamento físico; ainda precisam de validação da convenção no renderer. O preview de displacement usa amostras de 16 bits reduzidas a no máximo 512², textura float com nearest e geometria subdividida. Não é um oráculo de deslocamento. Os PNGs exportados preservam resolução total.
- Ambientes são variações de luz e intensidade sobre o mesmo IBL procedural, não HDRIs exclusivos. FPS só é exibido durante rotação; não mede compute. Não há garantia de 120 FPS. Os mapas PNG completos passam pelo IPC em v0.1; 4K é experimental e pode demandar muita memória. Não há biblioteca persistente, cancelamento de processamento, exportação individual nativa ou suporte de produção ainda.
- Inspector calcula RMSE sobre escalares (luminância albedo e canal Y normal); não é auditoria vetorial completa de emendas. Não há aprovação automática. Mistura de bordas pode apagar detalhes. O padrão xadrez é periódico mas seus texels de bordas podem diferir legitimamente; não exigir RMSE zero universal.
- Presets antigos com displacement e intensidade contraditórios são rejeitados, em vez de corrigidos silenciosamente. Ajuste a intensidade legada ou remova-a e mantenha `physicalDisplacementMm`. Campos desconhecidos são descartados na normalização; tipos/valores conhecidos inválidos são rejeitados. O round-trip testa o contrato, não a UI.
- UI recriada a partir da identidade e controles exportados; não é reprodução pixel a pixel. CSS próprio com Tailwind; componentes shadcn/ui, Playwright, Criterion, SIMD explícito e wgpu são próximos marcos, não implementados.

## Status de validação nesta entrega

- Node: `npm test` 4 testes executados e aprovados; análise sintática de TS/TSX via TypeScript global executada.
- Rust e Tauri: testes escritos, não executados (toolchain Rust ausente). Dependências npm não puderam ser instaladas no ambiente; typecheck completo, build Vite, execução WebGL e build desktop não foram validados. Nenhuma requisição Gemini real, nenhuma chave usada. Ver `docs/VALIDATION.md`.
