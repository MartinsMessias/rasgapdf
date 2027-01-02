# Examples

- `llamaindex_citation.py` — Spatial Citation grounding with LlamaIndex's
  `CitationQueryEngine`: every cited source anchored to its page + bbox.
  Runs offline with MockLLM/MockEmbedding; set `OPENAI_API_KEY` for real
  answers.
- `langchain_spatial_rag.ipynb` — Spatial RAG notebook: ingest with
  `RasgaPDFLoader(mode='elements')`, embed into FAISS, query, and draw
  the retrieved bbox highlight. Executed outputs are committed.
