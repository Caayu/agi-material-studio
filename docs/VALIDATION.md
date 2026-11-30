# Gate v0.1 (proposto)

| Gate | Comando / evidência | Status inicial |
|---|---|---|
| Preset canonical | npm test | 4/4 PASS (Node 22.16.0) |
| Sintaxe TS/TSX | TypeScript createSourceFile parseDiagnostics | 4 arquivos sem erros sintáticos |
| Typecheck frontend | npm run build | Não executado: dependências indisponíveis |
| Core Rust | cargo test -p agi-material-core | 5 testes escritos, não executados |
| IPC/API parser | cargo test -p agi-material-studio | 1 teste escrito, não executado |
| Desktop | cargo check -p agi-material-studio; npm run tauri dev | Não executado |
| Calibration S01 | Exportar e medir todos pixels, comparar 3 modos | Pendente |
| Import/flat pigment | Sem normal/AO artificial em cores contrastantes | Pendente |
| Metal/oxidação | Máscara sintética 75% metal, 25% dielétrico | Pendente |
| Reprocess | Mesma origem e configuração, mapas idênticos; zero rede | Pendente |
| Gemini | Uma geração autorizada com chave do usuário | Pendente |

Não confundir fixture sintética com validação da classificação de ferrugem em fotografia. A resolução física e as convenções precisam de teste analítico adicional multi-resolução, e a precisão de PNG deve ser verificada independentemente. O normal 128,128,255 é uma quantização, não um vetor exato. Um PNG de height constante pode ter um único nível e ainda ser 16 bit. Não exigir 65.536 níveis usados.

## Próximo agente de código

Antes de acrescentar features, rode os gates acima na máquina do usuário, gere lockfiles, corrija problemas de compilação encontrados, compare a documentação oficial do endpoint Gemini e valide os testes com evidências. Execute primeiro sem credencial e confirme nenhuma rede no caminho procedural/import. Não execute API paga sem autorização. Registre logs e gere pacote do S01. Preserve a baseline, não publique nem marque v0.1 concluída antes da aprovação humana.
