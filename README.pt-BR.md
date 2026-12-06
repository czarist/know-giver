<p align="center">
  <img src="crates/ui/assets/icon.png" width="128" height="128" alt="Ícone do Know Giver: Thoth como babuíno sob a lua crescente, em gravura, num ladrilho de jade">
</p>

<h1 align="center">Know Giver</h1>

<h3 align="center">Sua prova. Seu plano. Um professor que conversa com você.</h3>

<p align="center">
  <a href="README.md">English</a> · <a href="README.pt-BR.md">Português (Brasil)</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.zh-Hans.md">简体中文</a> · <a href="README.zh-Hant.md">繁體中文</a>
</p>

<p align="center">
  <b>Um app de desktop que monta planos de estudo para provas, feito em Rust puro.</b><br>
  Envie o PDF do edital, receba um plano semana a semana e estude em voz alta com um tutor que escuta, explica e faz perguntas.
</p>

<p align="center">
  <a href="https://www.rust-lang.org"><img alt="Pure Rust, 2024 edition" src="https://img.shields.io/badge/pure%20Rust-2024-3f8f7c?style=flat-square&logo=rust&logoColor=white"></a>
  <a href="https://github.com/emilk/egui"><img alt="UI: egui" src="https://img.shields.io/badge/UI-egui%200.36-2c6b5c?style=flat-square"></a>
  <a href="https://www.sqlite.org"><img alt="Storage: SQLite" src="https://img.shields.io/badge/storage-SQLite-2c6b5c?style=flat-square&logo=sqlite&logoColor=white"></a>
  <a href="https://typst.app"><img alt="Handouts: Typst" src="https://img.shields.io/badge/handouts-Typst-2c6b5c?style=flat-square&logo=typst&logoColor=white"></a>
  <a href="https://huggingface.co/nvidia/nemotron-3.5-asr-streaming-0.6b"><img alt="Speech to text: Nemotron, Parakeet and Whisper" src="https://img.shields.io/badge/speech-Nemotron%20%C2%B7%20Parakeet%20%C2%B7%20Whisper-2c6b5c?style=flat-square&logo=huggingface&logoColor=white"></a>
  <a href="https://github.com/rhasspy/piper"><img alt="Voices: Piper and Kokoro" src="https://img.shields.io/badge/voices-Piper%20%C2%B7%20Kokoro-2c6b5c?style=flat-square"></a>
  <img alt="AI: OpenAI-compatible APIs and GitHub Copilot" src="https://img.shields.io/badge/AI-OpenAI--compatible-2c6b5c?style=flat-square&logo=ollama&logoColor=white">
  <img alt="Sign in: ChatGPT, Claude Code, GitHub Copilot" src="https://img.shields.io/badge/Sign%20in-ChatGPT%20%C2%B7%20Claude%20Code%20%C2%B7%20Copilot-2c6b5c?style=flat-square&logo=openid&logoColor=white">
  <a href="https://github.com/ggml-org/llama.cpp"><img alt="Handwriting OCR: PaddleOCR-VL on llama.cpp" src="https://img.shields.io/badge/OCR-PaddleOCR--VL%20%C2%B7%20llama.cpp-2c6b5c?style=flat-square"></a>
  <img alt="GPU acceleration: CUDA, Vulkan and Metal" src="https://img.shields.io/badge/GPU-CUDA%20%C2%B7%20Vulkan%20%C2%B7%20Metal-2c6b5c?style=flat-square&logo=vulkan&logoColor=white">
  <img alt="Windows" src="https://img.shields.io/badge/-Windows-2c6b5c?style=flat-square&logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0id2hpdGUiPjxwYXRoIGQ9Ik0wIDBoMTEuNHYxMS40SDB6TTEyLjYgMEgyNHYxMS40SDEyLjZ6TTAgMTIuNmgxMS40VjI0SDB6TTEyLjYgMTIuNkgyNFYyNEgxMi42eiIvPjwvc3ZnPg%3D%3D&logoColor=white&labelColor=111111">
  <img alt="macOS" src="https://img.shields.io/badge/-macOS-2c6b5c?style=flat-square&logo=apple&logoColor=white&labelColor=111111">
  <img alt="Linux" src="https://img.shields.io/badge/-Linux-2c6b5c?style=flat-square&logo=linux&logoColor=white&labelColor=111111">
  <a href="#license"><img alt="License: MIT OR Apache-2.0" src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-2c6b5c?style=flat-square&logo=opensourceinitiative&logoColor=white"></a>
  <a href="https://github.com/czarist/know-giver/tags"><img alt="Latest version" src="https://img.shields.io/github/v/tag/czarist/know-giver?sort=semver&label=version&color=2c6b5c&style=flat-square&logo=github&logoColor=white"></a>
  <img alt="Languages: Portuguese, English, Japanese, Korean, Simplified and Traditional Chinese" src="https://img.shields.io/badge/languages-pt--BR%20%C2%B7%20en%20%C2%B7%20ja%20%C2%B7%20ko%20%C2%B7%20zh--Hans%20%C2%B7%20zh--Hant-2c6b5c?style=flat-square">
  <img alt="Local-first voice" src="https://img.shields.io/badge/voice-local--first-2c6b5c?style=flat-square">
  <a href="https://github.com/czarist/know-giver/actions/workflows/packages.yml"><img alt="Native packages build" src="https://img.shields.io/github/actions/workflow/status/czarist/know-giver/packages.yml?label=packages&style=flat-square&logo=githubactions&logoColor=white"></a>
</p>

<br>

<p align="center">
  <img src="docs/images/pt-BR/lesson.png" alt="Uma aula por voz: o retrato do professor com legendas ao vivo, o quadro com os pontos-chave e o bloco do microfone do aluno" width="100%">
</p>

<p align="center">
  <a href="#do-edital-ao-plano">Edital → plano</a> ·
  <a href="#aulas-por-voz">Aulas por voz</a> ·
  <a href="#um-quadro-que-mostra-não-só-fala">Quadro</a> ·
  <a href="#professores-e-vozes">Professores</a> ·
  <a href="#leia-e-destaque-suas-apostilas">Leitor</a> ·
  <a href="#prática-revisão-e-apostilas">Prática</a> ·
  <a href="#discursivas">Discursivas</a> ·
  <a href="#primeiro-acesso">Primeiro acesso</a> ·
  <a href="#privado-por-padrão">Privacidade</a> ·
  <a href="#começo-rápido">Começo rápido</a> ·
  <a href="#desenvolvimento">Desenvolvimento</a>
</p>

<br>

## Do edital ao plano

O edital é lido no seu computador; só o conteúdo programático vai para a IA.

- **Escolha o cargo.** Alguns editais têm vários cargos. O Know Giver encontra todos e
  pergunta para qual você vai concorrer, então o plano traz as matérias comuns e só as
  específicas do *seu* cargo.
- **Sua rotina.** O número de semanas e de horas por semana define um plano por semana,
  matéria e tópico. Na aba Plano de Estudo, agrupe os tópicos por semana, matéria ou
  dificuldade. Dá para manter vários concursos lado a lado.
- **PDF escaneado.** Páginas sem texto podem ser transcritas por um modelo de visão que
  você configura.

<p align="center">
  <img src="docs/images/pt-BR/edital-roles.png" alt="Escolha do cargo num edital com vários cargos" width="80%">
</p>

## Aulas por voz

Você fala e o tutor responde em voz alta, como numa chamada com um professor paciente.

### 🎙️ Escuta
Reconhecimento de fala local: **Parakeet** para as legendas ao vivo enquanto você fala e
**Whisper** como segunda opinião em respostas curtas ou duvidosas. O microfone fica aberto
a aula toda, vozes baixas são amplificadas antes do reconhecimento, e a sua vez termina
depois de uma pausa que você escolhe nas Configurações, para dar tempo de pensar numa
palavra.

O **Nemotron 3.5** (NVIDIA) é o reconhecimento de voz padrão a partir de 8 GB de
memória; abaixo disso, o padrão continua sendo o Parakeet. Dá para trocar em Configurações → Voz. O Nemotron recebe o
idioma em vez de adivinhar e, nos primeiros testes, errou cerca de metade do que o
Parakeet erra. Roda com CUDA nas placas NVIDIA, Vulkan nas AMD e Intel e, sem placa
dedicada, no processador.

### 🗣️ Fala
O tutor começa a falar já na primeira frase da resposta, diz "Hum." enquanto pensa e
escuta quando você aperta o microfone (ou segura Espaço), ou sozinho quando termina com uma
pergunta. Apertar o microfone enquanto ele fala faz ele parar. As legendas acompanham a voz,
frase a frase, e a transcrição fica aberta ao lado da aula, onde você também pode digitar.
O botão de pausa (⏸) segura o tutor no meio da frase sem perder o resto da resposta, e o
play (▶), aceso só enquanto está pausado, continua de onde parou.

### 🧭 Uma aula com começo e fim
Cada aula segue um roteiro feito a partir da apostila do tópico (ou escrito pelo
professor): cada etapa traz os pontos-chave da apostila, o professor confere se você
entendeu antes de seguir, e tudo o que o quiz vai perguntar é visto no caminho. Você sempre
sabe onde está ("Etapa 2 de 5"), e a aula fecha com um resumo e o convite para o quiz.
Escolha aulas **Rápida**, **Normal** ou **Completa** nas Configurações. Aulas feitas ganham
um visto no plano e guardam o roteiro, o quadro e o fechamento para rever depois. Saiu no
meio? **Continuar aula** retoma de onde parou. Palavras e frases em inglês podem ser lidas
por uma voz em inglês.

### 🧠 Ensino
Qualquer modelo compatível com a API da OpenAI (Ollama, LiteLLM, GLM, …) por trás de prompts
de tutor escritos para conversa falada: falas curtas, uma ideia por vez, perguntas de volta
para você. Os prompts seguem o idioma do app: português por padrão, inglês quando o app está
em inglês.

## Um quadro que mostra, não só fala

Além dos pontos-chave, o tutor escreve **fórmulas**, **diagramas**, **tabelas
comparativas**, **linhas do tempo**, **mapas mentais**, **dicas de prova** e **exemplos
resolvidos**, e mostra **imagens** da Wikipédia (só o termo de busca sai do seu
computador).

<p align="center">
  <img src="docs/images/pt-BR/whiteboard.png" alt="Itens do quadro: fórmula, diagrama, tabela, linha do tempo, mapa mental e dica de prova" width="80%">
</p>

## Professores e vozes

Escolha quem dá a aula: **Helena**, **Lia**, **Rafael** ou **Otávio**.
Retratos a nanquim que respiram, piscam, acenam com a cabeça enquanto você fala e mexem os
lábios com a voz: humanos o bastante para conversar, desenhados o bastante para não
causar estranheza.

Dez vozes, metade femininas, do **Piper** e do **Kokoro**, todas rodando no seu
computador, mais quatro vozes em inglês para trechos em inglês (sotaques americano e
britânico). No macOS só as vozes Kokoro estão disponíveis: o Piper não tem versão
oficial que funcione lá.

<p align="center">
  <img src="docs/images/teachers.png" alt="Os quatro professores nos seus estados: em repouso, ouvindo, pensando e falando" width="70%">
</p>

## Leia e destaque suas apostilas

As apostilas geradas abrem dentro do app, página por página, exatamente como o PDF.
Arraste sobre um trecho para destacar, clique nele para escrever uma nota e encontre todos
os destaques na lista lateral. Navegue pelo sumário, digite uma página, arraste a página
para movê-la ou clique com a rodinha do mouse para rolar sozinho. O Know Giver lembra onde
você parou e quanto já leu de cada apostila, e salva um PDF com os seus destaques quando
você quiser.

<p align="center">
  <img src="docs/images/pt-BR/reader.png" alt="Uma apostila aberta no leitor, com um trecho destacado, a nota na lista lateral e a barra de progresso da leitura" width="100%">
</p>

## Prática, revisão e apostilas

- **Quizzes** no estilo da banca, com explicações; questões reais de provas anteriores
  quando você as envia. Múltipla escolha ou itens de certo e errado no estilo Cebraspe,
  com a nota líquida da banca (cada erro anula um acerto).
- **Caderno de erros**: toda questão que você erra fica guardada até você acertar; ela abre
  o próximo quiz do tópico e o professor a retoma na aula.
- **Revisão espaçada (SM-2)**: os tópicos voltam pouco antes de você esquecer, como três
  perguntas lidas em voz alta que você pode responder falando. A apostila do tópico
  abre ao lado das perguntas para consulta.
- **Código formatado**: no chat da aula, no quiz e na revisão, o código aparece num bloco
  monoespaçado e colorido; o professor comenta o código e nunca o lê em voz alta.
- **Provas anteriores e material**: provas anteriores (com gabarito, no mesmo arquivo ou
  em outro) e apostilas da banca, filtradas pelo seu conteúdo programático, com o motivo
  de tudo o que fica de fora.
- **Apostilas** por tópico, matéria ou plano inteiro, com imagens, cartões de exercícios e
  gabarito, salvas em PDF.
- **Progresso** por matéria e **tempo de estudo diário**, que conta só o estudo ativo.

## Simulados

Uma prova inteira no formato do edital, com tempo marcado. **Ler do edital** encontra
quantas questões cada matéria tem, o tempo, se é múltipla escolha ou certo/errado, se uma
errada anula uma certa e se há redação; o app confere esses números no texto do edital e você
pode ajustar qualquer um. **Gerar simulado** escreve questões novas no estilo da banca para
cada matéria, distribuídas pelos tópicos do plano (as provas anteriores que você adicionou
guiam o estilo), e um tema de redação quando o edital prevê prova discursiva.

Faça **na tela**, com o relógio no canto, ou **imprima**: um PDF com o caderno de questões em
duas colunas, a folha de redação com linhas numeradas e o cartão-resposta com marcadores nos
cantos. Fazendo no papel, você passa as marcações para o cartão-resposta do app e entrega. O
relógio continua se você sair da tela ou fechar o app, e só uma prova corre por vez. A nota é
conta simples sobre o gabarito salvo, por matéria e com os pesos do edital: certas, erradas,
em branco, tempo usado e se passou do tempo. As erradas vão para o caderno de erros, a redação
vai para as Discursivas para ser fotografada e corrigida, e o gabarito comentado abre logo
abaixo. Vêm junto dez desafios novos.

<table>
  <tr>
    <td><img src="docs/images/pt-BR/mock.png" alt="Simulados: o formato lido do edital, o botão para gerar e os resultados anteriores"></td>
    <td><img src="docs/images/pt-BR/mock-sitting.png" alt="Prova em andamento: o relógio no canto, as questões na tela e o cartão-resposta"></td>
    <td><img src="docs/images/pt-BR/mock-result.png" alt="Resultado: pontos por matéria, certas, erradas e em branco, e o tempo usado"></td>
  </tr>
</table>

## Desafios e conquistas

A tela **Conquistas** tem **164 desafios** em 36 famílias, e cada nível vale uma conquista
original (jade, lua crescente, gravura como a marca do app). Em cada plano: aulas, quizzes,
acertos e gabaritos perfeitos, questões erradas recuperadas, tópicos estudados e a parte do
edital coberta, semanas do plano em dia, tópicos e matérias dominados, revisões, provas da
banca, apostilas e destaques, e discursivas quando o edital tem. Somando todos os planos:
horas e dias de estudo, planos criados e a própria coleção. Primeiro Passo, Volta por Cima,
Plano em Movimento e Semana em Dia têm nome próprio.

Cada família é uma linha: o próximo nível, quanto falta (2/3), "nível 3 de 11" e um botão
para a aula, o quiz ou a revisão. A tela Hoje mostra o próximo, com discrição. A vitrine tem
todas as conquistas, com filtro de obtidas e bloqueadas e os detalhes ao passar o mouse;
o nível aparece na cor do aro e em um a três pontos. As conquistas vêm só de regras no
código, a partir do seu estudo salvo, nunca da IA; cada plano tem o próprio progresso. O
estudo de antes deste recurso também conta; quando o histórico não diz o dia, o cartão avisa.
Um aviso curto aparece depois que a aula ou o quiz termina, nunca no meio, e uma vez só. Sem
pontos, sem ranking, sem sequência a perder.

<table>
  <tr>
    <td><img src="docs/images/pt-BR/challenges.png" alt="Conquistas: uma linha por família com o nível, o progresso e um botão para a próxima aula ou quiz"></td>
    <td><img src="docs/images/pt-BR/showcase.png" alt="A vitrine de conquistas: as obtidas em cores com a data; as bloqueadas em cinza com o progresso"></td>
  </tr>
</table>

**Sons e comemorações.** Sons de interface suaves e graves, um diferente para cada tipo de botão, um toque para acertos e uma pequena fanfarra com confete ao terminar um quiz ou uma aula ou ganhar um desafio. Desligue todos, ou um grupo de cada vez (ao passar o mouse, botões, menu lateral…), em Configurações → Sons e animações; as animações também se desligam ali. Os sons ficam em silêncio enquanto o microfone ouve você.

## Discursivas

Quando o edital tem redação ou prova discursiva, aparece a área **Discursivas**. Ela nunca
aparece para um edital sem essa prova. Um plano criado antes pode ter o edital lido de novo
(**Revalidar edital**) sem perder tópicos, progresso ou apostilas.

- **Propostas a partir do seu plano**: redação dissertativa, questão discursiva técnica ou
  estudo de caso, sobre tópicos que você escolhe ou sobre o que você estudou e errou. Os
  critérios e a pontuação aparecem antes de você escrever: os do edital (com o trecho
  citado), os seus ou os genéricos do Know Giver, sempre identificados. O padrão de
  resposta fica escondido até a entrega.
- **Escreva à mão e envie fotos**: páginas em JPEG ou PNG, que podem ser giradas,
  reordenadas, trocadas ou removidas antes do envio. Fotos escuras, borradas ou cortadas são
  sinalizadas, e o app pede uma nova em vez de dar nota.
- **Confira a leitura**: foto e transcrição lado a lado. Sua grafia e seus erros são
  mantidos; palavras incertas são marcadas e nunca tiram ponto. Corrigir a leitura fica
  separado da leitura original do modelo; reescrever a resposta vira uma nova versão.
- **Nota formativa**: uma estimativa por critério e no total (somada pelo app), com
  citações conferidas no seu texto, pontos fortes, problemas com sugestões, três
  prioridades e tópicos para revisar. Depois, o padrão de resposta.
- **Evolução**: notas por critério entre tentativas avaliadas com a mesma grade, problemas
  de leitura da foto separados dos de escrita e de conteúdo, e dificuldades recorrentes com
  exemplos das suas próprias tentativas.

Por padrão, as fotos são lidas localmente pelo PaddleOCR-VL 1.5 (0,9B), usando o runtime
`llama-server` v0.8.0 do [🦙 llama.cpp](https://github.com/ggml-org/llama.cpp); o primeiro
download do modelo é de cerca de 1,82 GB pelo Hugging Face. Em Configurações → IA, você
pode escolher explicitamente a API externa do modelo de visão configurado, que receberá
as fotos. O Copilot aceita apenas texto, então sempre usa o OCR local. **Testar leitura de
imagem** confere o backend selecionado. Ainda não medimos os requisitos mínimos de hardware
nem a precisão em manuscritos; confira toda transcrição antes da correção. Uma foto pode
ter uma página ou um caderno aberto com duas páginas lado a lado. O build segue a placa de
vídeo dedicada, como no reconhecimento de fala: CUDA nas placas NVIDIA (o build CUDA oficial
do llama.cpp, cerca de 590 MB, baixado com o modelo ou depois na mesma tela), 🔺
[Vulkan](https://www.vulkan.org/) nas placas AMD e Intel Arc (incluído nos pacotes de Windows e
Linux) e o processador sem placa dedicada. Um build de GPU que não inicia passa para o
próximo e, por fim, para o processador. No macOS, usa CPU.
O instalador do Windows inclui as bibliotecas C++ e o carregador Vulkan; para usar a GPU,
é necessário ter o driver compatível instalado.

<table>
  <tr>
    <td><img src="docs/images/pt-BR/writing-check.png" alt="Conferência da transcrição: a página fotografada ao lado do texto editável, com as palavras incertas listadas"></td>
    <td><img src="docs/images/pt-BR/writing.png" alt="Uma redação avaliada: critérios do edital, nota estimada por critério com citações, problemas e sugestões"></td>
  </tr>
</table>

<table>
  <tr>
    <td><img src="docs/images/pt-BR/today.png" alt="Hoje: sequência de dias, revisões pendentes e próximo passo"></td>
    <td><img src="docs/images/pt-BR/board.png" alt="Banca: questões de provas anteriores ligadas ao plano, com as fora do escopo separadas"></td>
  </tr>
</table>

## Primeiro acesso

Cinco passos curtos antes de tudo: idioma, seu nome, um professor, o serviço de IA com sua
chave de API ou login da conta e os termos. Escolha entre 22 fornecedores com seus logos:
**Z.ai** é a recomendação de custo-benefício e **Claude** a de maior acerto, cada um com o
link para criar a chave. Carregue os modelos que a sua chave pode usar ou digite qualquer
nome de modelo. Depois vem um tour rápido pelas telas. Planos já criados são mantidos.

O GitHub Copilot pode ser conectado com sua conta GitHub pelo Copilot CLI oficial, sem
chave de API. O CLI normalmente guarda as credenciais no chaveiro do sistema operacional;
se ele estiver indisponível, pode recorrer a um arquivo de configuração sem criptografia
(`~/.copilot/config.json`). O Know Giver não guarda as credenciais no banco. Esta
integração aceita texto, não imagens.

**Entre com uma conta que você já tem.** O passo da IA abre em *Entrar com conta*, para quem paga um plano de chat e nunca criou uma chave de API: **ChatGPT** (o *Sign in with ChatGPT* oficial da OpenAI: as aulas entram no limite do seu plano), **Claude** (pelo Claude Code, o programa oficial da Anthropic, com a sua conta Claude Pro ou Max; o Know Giver pode instalá-lo para você) e **GitHub Copilot**. Cada um faz o login na página do próprio dono; o Know Giver nunca vê a sua senha. O Know Giver não é afiliado à OpenAI, à Anthropic nem ao GitHub.

<p align="center">
  <img src="docs/images/pt-BR/setup-ai-account.png" alt="Aba Entrar com conta do passo da IA: ChatGPT, Claude e GitHub Copilot, cada um com o seu botão de login" width="60%">
</p>

**Grátis ou pago.** Além de *Entrar com conta*, o passo da IA tem mais duas abas. *Pagos* mostra os serviços recomendados
(Z.ai pelo custo-benefício, Claude pela precisão). *Gratuitos* lista serviços com plano
grátis (Gemini, Mistral, OpenRouter, Groq, NVIDIA, GitHub Models, e Ollama ou LM Studio no
seu computador), cada um com o modelo coberto, o que faz com o que você envia (alguns planos
grátis treinam modelos com isso) e um link para os limites e as regras.

**O jeito de estudar da sua região.** Aulas, quizzes, apostilas e discursivas seguem como se
estuda para provas onde você mora: no Brasil, itens certo/errado do Cebraspe e questões de
cinco alternativas da FCC e da FGV, e redação contada em linhas; no Japão, cinco
alternativas e o 小論文 contado em caracteres; na Coreia do Sul, as quatro alternativas
dos concursos públicos e as cinco do 수능, com redação; na China continental, o 行测 e o 申论; em
Taiwan e Hong Kong, os formatos dos concursos de lá; nos EUA e no Reino Unido, testes
padronizados, o bar exam e os mark schemes. O edital e as provas anteriores sempre vêm
primeiro.

<p align="center">
  <img src="docs/images/pt-BR/setup-ai-free.png" alt="Aba Gratuitos do passo da IA: serviços com plano grátis, o modelo coberto e o que fazem com os seus dados" width="60%">
</p>

<table>
  <tr>
    <td><img src="docs/images/pt-BR/setup-ai.png" alt="Primeiro acesso, passo da IA: fornecedores recomendados, escolha do serviço, chave de API ou login da conta e modelo"></td>
    <td><img src="docs/images/pt-BR/setup-terms.png" alt="Primeiro acesso, passo dos termos: os pontos principais, os termos de uso completos e a caixa de aceite"></td>
  </tr>
</table>

<p align="center">
  <img src="docs/images/pt-BR/tour.png" alt="O tour guiado: o item Aula marcado na barra lateral com um cartão explicando a tela" width="80%">
</p>

**Trocando de computador.** Configurações → *Levar para outro computador* salva seus planos, desempenho, apostilas, discursivas e preferências num único arquivo `.kgbackup`. No computador novo, abra-o já na primeira tela da configuração (*Importar backup*) ou nas Configurações: só falta configurar a IA, porque o serviço de IA, a chave, os modelos e as contas conectadas nunca vão no arquivo. Importar substitui os estudos daquele computador, depois de guardar uma cópia deles na pasta `backups` dos dados do app.

**Durante a aula.** O botão de fones troca o microfone e o som (para um headset, por exemplo) sem parar a aula; Configurações → Microfone e som guarda a escolha. O quadro guarda tudo o que foi escrito na aula, com setas para voltar, e mostra código num painel escuro com números de linha e cores de sintaxe. Termos em inglês são ditos pela própria voz do tutor, com pronúncia brasileira, e aparecem como se escrevem. O chat aceita emojis coloridos, e você pode reagir ao que o tutor diz como no Teams (👍 ❤️ 😂 😮 😕 🙏): o tutor lê a reação e o seu humor, e 😕 traz outra explicação.

**Minhas preferências de estudo.** O tutor anota como você gosta de aprender (exemplos práticos, ritmo mais devagar, o que você acha difícil) e lê essas anotações no começo de cada aula. Elas são um arquivo de texto que você edita em Configurações → Minhas preferências de estudo ou em qualquer editor; o que você escreve vale mais. Ficam no seu computador, vão para a IA junto com a aula e acompanham o backup. Ligadas por padrão; desligue no mesmo lugar.

## Privado por padrão

- O reconhecimento de fala e as vozes rodam no seu computador. As gravações nunca saem
  dele.
- Seus dados (banco SQLite, modelos, log) ficam em `%LOCALAPPDATA%\KnowGiver`, ou em
  `KG_DATA_DIR` quando definido.
- Por padrão, as fotos manuscritas são lidas localmente e não saem deste computador. Se
  você escolher explicitamente a API externa de visão em Configurações → IA, as fotos serão
  enviadas ao fornecedor; no Copilot, o OCR é sempre local. Antes do envio, o app informa
  o destino. As fotos ficam na pasta de dados e são apagadas junto com a tentativa. Os logs
  nunca guardam imagens, respostas ou chaves. Páginas de PDFs escaneados só são enviadas ao
  modelo de visão configurado quando você pede a leitura. A instalação do OCR local baixa
  cerca de 1,82 GB do Hugging Face.
- Ao abrir, o app pergunta ao GitHub qual é a versão mais recente; só esse pedido sai, e
  Configurações → Sobre e atualizações desliga a busca.
- Sem conta, telemetria ou anúncios. Leia os [Termos de Uso](docs/legal/terms-of-use.pt-BR.md)
  e a [Política de Privacidade](docs/legal/privacy-policy.pt-BR.md) (LGPD), também
  mostrados no app.

## Instalação

Cada versão sai como um [release no GitHub](https://github.com/czarist/know-giver/releases/latest), com pacotes para Windows (x64), macOS (Apple silicon) e Linux (x86_64). Um comando baixa a mais recente, confere com os checksums do release e instala para o seu usuário, sem precisar de administrador. Seus planos e o seu progresso continuam.

**Requisitos do sistema:** mínimo de 8 GB de memória. Recomendado: 16 GB e placa de vídeo dedicada com 4 GB. A partir de 8 GB, a voz é reconhecida pelo Nemotron (numa placa dedicada de 2 GB ou mais, com CUDA nas NVIDIA e Vulkan nas AMD e Intel; sem ela, no processador); abaixo de 8 GB, pelo Parakeet. Cerca de 2 GB de disco para os modelos de voz e de reconhecimento, baixados quando você precisa deles pela primeira vez.

**Windows** (PowerShell):

```powershell
irm https://raw.githubusercontent.com/czarist/know-giver/main/scripts/install.ps1 | iex
```

**macOS** (Terminal):

```bash
curl -fsSL https://raw.githubusercontent.com/czarist/know-giver/main/scripts/install.sh | bash
```

**Linux** (terminal):

```bash
curl -fsSL https://raw.githubusercontent.com/czarist/know-giver/main/scripts/install.sh | bash
```

No Windows, vai para `%LOCALAPPDATA%\Programs\KnowGiver`, com atalho no menu Iniciar; no macOS, para `~/Applications/Know Giver.app`; no Linux, para `~/.local/opt/KnowGiver`, com o comando `know-giver` e um atalho no menu de aplicativos.

Se o Claude Code não estiver instalado, a primeira instalação também oferece instalá-lo com o instalador oficial da Anthropic, para você usar uma assinatura Claude. O Know Giver também pode instalá-lo depois, pelo passo da IA.

Na primeira instalação, o instalador pergunta se você quer um **atalho na área de trabalho**; as atualizações mantêm a escolha. **Para desinstalar**: no Windows, Configurações → Aplicativos → Know Giver (ou *Desinstalar Know Giver* no menu Iniciar, e também `unins000.exe` na pasta do programa); no macOS, `"~/Applications/Know Giver.app/Contents/Resources/uninstall.sh"`; no Linux, `~/.local/opt/KnowGiver/uninstall.sh`. O desinstalador pergunta se deve apagar também os seus dados de estudo e os mantém, a menos que você diga sim.

**Atualizações:** quando sai uma versão nova, uma barra discreta no topo do app oferece a atualização com um botão verde de download. O app baixa, confere, instala e abre de novo. Se o limite de consultas do GitHub se esgotar (um endereço de internet compartilhado por muitas casas), o app lê a página da versão. Configurações → Sobre e atualizações desliga a busca.

## Começo rápido

```bash
cargo run --release
```

O primeiro acesso pede cinco coisas antes de abrir o resto: idioma, seu nome, um
professor, o serviço de IA com a sua chave e o aceite dos termos. Escolha o fornecedor e o
modelo na lista (**Z.ai** é a recomendação de custo-benefício, **Claude** a de maior
acerto, cada um com o link para criar a chave) ou carregue os modelos que a sua chave pode
usar. Depois vem um tour rápido pelas telas. Planos já criados são mantidos.

Fechar a janela mantém o app na bandeja do sistema: dois cliques no ícone reabrem a janela, e um clique abre o menu (abrir ou sair). Abrir o Know Giver de novo com ele já aberto traz de volta a mesma janela; nunca há duas cópias nem dois ícones na bandeja. Na instalação, você escolhe se ele inicia com o sistema e se quer receber lembretes de estudo (a cada 3 horas por padrão, de 30 minutos a 8 horas em Configurações); as duas opções começam desativadas. O lembrete é uma janelinha do Know Giver no canto da tela, com as matérias mais atrasadas e um botão para começar a estudar. Os lembretes aparecem quando você está longe do app (na bandeja, minimizado ou atrás de outras janelas), nunca durante aula, quiz ou revisão, e só enquanto houver matérias pendentes no plano ativo.

Para desenvolvimento, o `.env` (copie o `.env.example`) ainda pode definir o endereço e os
modelos; ele tem prioridade sobre variáveis globais com o mesmo nome. A `OPENAI_API_KEY`
só é usada com o endereço que vem junto (`OPENAI_API_BASE`); para outro serviço, digite a
chave dele em Configurações e salve. Baixe os modelos de
fala nas Configurações. Rust 1.95 ou mais novo.

**Pacote para Windows:**

```powershell
powershell -ExecutionPolicy Bypass -File scripts\package.ps1
```

Gera `dist\KnowGiver-<versão>-windows-x64.zip`, e também um instalador quando o
[Inno Setup 6](https://jrsoftware.org/isinfo.php) está instalado.

## Desenvolvimento

```
crates/
  app/      # binário know-giver (ponto de entrada, ícone)
  ui/       # interface egui (telas, tema, traduções)
  engine/   # estado do app, comandos, trabalho em segundo plano, ciclo de voz
  study/    # planos, revisões (SM-2), quizzes, armazenamento SQLite
  ai/       # cliente compatível com OpenAI + prompts (crates/ai/prompts/{pt,en})
  audio/    # captura do microfone, STT Parakeet/Nemotron/Whisper, TTS Piper/Kokoro, reprodução, downloads
  pdf/      # extração do texto do edital, cargos
  handout/  # apostilas renderizadas em PDF com Typst
locales/    # traduções da interface (pt-BR, en)
tools/      # geradores de arte (ícone, retratos dos professores)
```

As dependências seguem um sentido só: `app → ui → engine → {study, ai, audio, pdf, handout}`.
Veja [docs/architecture.md](docs/architecture.md) (em inglês, como o resto da documentação
técnica).

```bash
cargo fmt
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

Compilar o workspace inteiro ocupa todos os núcleos da CPU por minutos. Numa máquina que
esquenta demais ou tem fonte fraca, limite os jobs: `cargo test -j 2 --workspace --
--test-threads=2` (ou `jobs = 2` em `[build]` no `.cargo/config.toml`).

Verificações manuais com os serviços reais (precisam do `.env` e de rede):

```bash
cargo run -p kg-ai --example live_check                          # todas as tarefas de IA (KG_PROMPT_LANG=en para prompts em inglês)
cargo run -p kg-engine --example e2e -- edital.pdf                # importar → plano → quiz → revisão → apostila
cargo run --release -p kg-audio --example parakeet_check -- <pasta-dos-modelos> fala.wav
cargo run --release -p kg-audio --example nemotron_check -- <pasta-dos-modelos> rec/   # Nemotron (pt-BR) × Parakeet, WAVs ou pastas
KG_SNAPSHOT_DIR=shots cargo test -p kg-ui snapshots -- --ignored  # gera um PNG de cada tela
```

Mais: [builds nativos/CUDA](docs/builds.md), [avaliação do Kokoro](docs/kokoro-evaluation.md),
[notas de validação](docs/validation-v0.15.md),
[conferência manual das discursivas](docs/validation-discursive.md).

## Créditos

- Ícone do app e arte da capa: Thoth como babuíno sob a lua crescente, num ladrilho de
  jade, por [Cezar Trentin](https://cezartrentin.dev) (`crates/ui/assets/art/thoth-tile.png`);
  `python tools/icon.py` gera os ícones do app e do Windows a partir dela.
- Fontes: [Inter](https://rsms.me/inter/) e [IBM Plex Mono](https://github.com/IBM/plex),
  SIL Open Font License (`crates/ui/assets/fonts`).
- Retratos dos professores (`crates/ui/assets/teachers`): "Lorelei", de Lisa Wischofsky,
  CC0 1.0, via [DiceBear](https://www.dicebear.com/styles/lorelei/); refeitos com
  `python tools/teachers.py`.
- Voz Dii (baixada sob demanda): [OpenVoiceOS/pipertts_pt-BR_dii](https://huggingface.co/OpenVoiceOS/pipertts_pt-BR_dii),
  CC BY-NC-ND 4.0, uso pessoal não comercial.
- Reconhecimento de fala Nemotron (baixado sob demanda): [nvidia/nemotron-3.5-asr-streaming-0.6b](https://huggingface.co/nvidia/nemotron-3.5-asr-streaming-0.6b),
  OpenMDW-1.1, executado pelo [NeMo-Speech.cpp](https://github.com/NVIDIA/NeMo-Speech.cpp) da NVIDIA, Apache-2.0.
- As imagens do quadro vêm da [Wikipédia](https://pt.wikipedia.org); a legenda indica o
  artigo, onde estão o autor e a licença de cada imagem.
- Ícones: [Lucide](https://lucide.dev), licença ISC (`crates/ui/assets/icons`).
- Emojis coloridos: [Twemoji](https://github.com/jdecked/twemoji), gráficos sob CC-BY 4.0 (`crates/ui/assets/emoji`).
- Ícones das conquistas (`crates/ui/assets/stickers`): SVGs originais feitos para o Know
  Giver, sob a licença do projeto.
- Logos dos fornecedores de IA: [Simple Icons](https://simpleicons.org), CC0
  (`crates/ui/assets/providers`); os logos são marcas dos seus donos, usados só para
  identificar cada serviço.

## Licença

Licenciado sob [MIT](LICENSE-MIT) ou [Apache License 2.0](LICENSE-APACHE), à sua escolha
(`MIT OR Apache-2.0`). Salvo indicação em contrário, qualquer contribuição enviada para
inclusão no projeto fica sob as duas licenças, sem termos adicionais.

Fontes, retratos e vozes de terceiros mantêm suas próprias licenças, listadas em
[Créditos](#créditos). Para relatar uma vulnerabilidade, veja [SECURITY.md](SECURITY.md).
