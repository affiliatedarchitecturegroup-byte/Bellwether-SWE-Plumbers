defmodule WorkflowServiceWeb.BoardController do
  use WorkflowServiceWeb, :controller

  alias WorkflowService.Workflow
  alias WorkflowService.Workflow.Board

  action_fallback WorkflowServiceWeb.FallbackController

  def index(conn, _params) do
    boards = Workflow.list_boards()
    render(conn, :index, boards: boards)
  end

  def create(conn, %{"board" => board_params}) do
    with {:ok, %Board{} = board} <- Workflow.create_board(board_params) do
      conn
      |> put_status(:created)
      |> put_resp_header("location", ~p"/api/v1/boards/#{board}")
      |> render(:show, board: board)
    end
  end

  def show(conn, %{"id" => id}) do
    board = Workflow.get_board!(id)
    render(conn, :show, board: board)
  end

  def update(conn, %{"id" => id, "board" => board_params}) do
    board = Workflow.get_board!(id)

    with {:ok, %Board{} = board} <- Workflow.update_board(board, board_params) do
      render(conn, :show, board: board)
    end
  end

  def delete(conn, %{"id" => id}) do
    board = Workflow.get_board!(id)

    with {:ok, %Board{}} <- Workflow.delete_board(board) do
      send_resp(conn, :no_content, "")
    end
  end
end