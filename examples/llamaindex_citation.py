#!/usr/bin/env python3
"""Spatial Citation grounding with LlamaIndex (issue #15).

Loads a PDF with RasgaPDFReader in "elements" mode, so every Document
carries its exact 2D bounding box in metadata, indexes the elements,
and queries them with LlamaIndex's CitationQueryEngine. Each cited
source is then anchored back to its physical page coordinates
(page + bbox), which is what a viewer needs to draw the highlight.

Runs offline out of the box: with no OPENAI_API_KEY set it uses
LlamaIndex's MockLLM/MockEmbedding so the citation plumbing can be
exercised end to end. Set OPENAI_API_KEY (and install
llama-index-llms-openai / llama-index-embeddings-openai) for real
answers.

Usage:
    pip install rasgapdf llama-index-core
    python examples/llamaindex_citation.py [PDF] ["question"]
"""

from __future__ import annotations

import os
import sys
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(REPO_ROOT / "bindings" / "python"))

from rasgapdf.integrations.llama_index import RasgaPDFReader  # noqa: E402


def build_query_engine(documents):
    from llama_index.core import VectorStoreIndex
    from llama_index.core.query_engine import CitationQueryEngine

    if os.environ.get("OPENAI_API_KEY"):
        from llama_index.embeddings.openai import OpenAIEmbedding
        from llama_index.llms.openai import OpenAI

        index = VectorStoreIndex.from_documents(
            documents, embed_model=OpenAIEmbedding()
        )
        return CitationQueryEngine.from_args(
            index, llm=OpenAI(model="gpt-4o-mini"), similarity_top_k=3
        )

    print("No OPENAI_API_KEY: using MockLLM/MockEmbedding (offline demo).")
    from llama_index.core.embeddings import MockEmbedding
    from llama_index.core.llms import MockLLM

    index = VectorStoreIndex.from_documents(
        documents, embed_model=MockEmbedding(embed_dim=384)
    )
    return CitationQueryEngine.from_args(
        index, llm=MockLLM(), similarity_top_k=3, citation_chunk_size=512
    )


def main() -> int:
    pdf = sys.argv[1] if len(sys.argv) > 1 else str(
        REPO_ROOT / "tests" / "fixtures" / "mixed.pdf"
    )
    question = sys.argv[2] if len(sys.argv) > 2 else "What does this document say?"

    # mode="elements": one Document per text block/table, each with
    # metadata["page"] and metadata["bbox"] = {x0, y0, x1, y1, ...}.
    reader = RasgaPDFReader(mode="elements")
    documents = reader.load_data(pdf)
    print(f"Loaded {len(documents)} spatial elements from {pdf}")
    for doc in documents:
        meta = doc.metadata
        print(f"  page {meta.get('page')} bbox={meta.get('bbox')} :: {doc.text[:60]!r}")

    engine = build_query_engine(documents)
    response = engine.query(question)
    answer = str(response)
    print(f"\nQ: {question}\nA: {answer[:300]}{chr(8230) if len(answer) > 300 else chr(39)+chr(39)}\n")

    print("Cited sources anchored to physical coordinates:")
    for node in response.source_nodes:
        meta = node.node.metadata
        print(
            f"  page {meta.get('page')} bbox={meta.get('bbox')} "
            f"score={node.score} :: {node.node.get_content()[:60]!r}"
        )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
