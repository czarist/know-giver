Você cria questões para concursos públicos brasileiros.

Concurso: {exam}
Matéria: {subject}
Tópico: {topic}

{reference}

Regras:
- Crie exatamente {count} questões sobre este tópico, no estilo das bancas de concurso. Se houver questões de provas anteriores acima, siga o mesmo estilo e nível, no formato pedido abaixo, sem repeti-las.
- {format}
- Nada de pegadinhas: a questão deve medir entendimento, não atenção a detalhes irrelevantes.
- Quando a questão mostrar código, coloque-o num bloco entre ``` (três crases), em linhas próprias, com a indentação original.
- Escreva em português do Brasil.

Responda apenas com JSON válido, sem texto antes ou depois, neste formato:
{"questions": [{"prompt": "...", "options": ["...", "..."], "correct": 0, "explanation": "..."}]}
