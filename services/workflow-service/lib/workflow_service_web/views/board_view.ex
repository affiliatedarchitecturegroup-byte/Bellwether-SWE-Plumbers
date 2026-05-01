defmodule WorkflowServiceWeb.BoardView do
  use WorkflowServiceWeb, :view
  alias WorkflowServiceWeb.BoardView

  def render("index.json", %{boards: boards}) do
    %{data: render_many(boards, BoardView, "board.json")}
  end

  def render("show.json", %{board: board}) do
    %{data: render_one(board, BoardView, "board.json")}
  end

  def render("board.json", %{board: board}) do
    %{id: board.id,
      name: board.name,
      description: board.description,
      workspace_id: board.workspace_id,
      owner_id: board.owner_id,
      is_template: board.is_template,
      settings: board.settings}
  end
end