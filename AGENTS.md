# AGI Material Studio — regras de desenvolvimento

Este repositório é independente de AGI Engine, AGI Motion e AGI Forge. Não alterar outros repositórios/worktrees. v0.1 é baseline candidata, não aprovada.

1. Correção matemática, realismo artístico, responsividade e performance mensurada são pilares. Nunca publicar métricas inventadas nem aprovar baseado apenas em relatório. Distinguir oráculo analítico, estimativas, medições e playtest.
2. Rust core é independente da interface e da API. Manter precisão de height em u16/float, dados lineares e albedo sRGB. Não reescalar altura automaticamente para toda a amplitude. Não impor ângulo médio de normal. Sem aleatoriedade não semeada.
3. Procedural/import/reprocess não fazem chamadas externas. IA é opcional e só roda após confirmação humana de custo. Nunca imprimir, persistir em texto ou exportar chave. Não fazer retries cobrados automaticamente.
4. Usar arquivos originais em reference/flow somente como evidência histórica, não fonte de verdade do runtime. Não copiar métricas fallback ou Flow SDK. Manter compatibilidade documentada com presets antigos.
5. Primeiro validar build local e os casos analíticos. Depois validar PNGs reais, render IBL, albedo unlit e dois materiais reais. Benchmarks pequenos, separados da correção. Não avançar para wgpu ou novos recursos antes do gate v0.1.
6. Relatar comandos executados, saídas, falhas, alterações, limitações e pendências. Não fazer push/tag nem usar subagentes pesados sem autorização. Não enfraquecer testes para passar.
