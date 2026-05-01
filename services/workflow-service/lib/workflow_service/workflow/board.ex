defmodule WorkflowService.Workflow.Board do
  use Ecto.Schema
  import Ecto.Changeset

  schema "boards" do
    field :name, :string
    field :description, :string
    field :workspace_id, :binary_id
    field :owner_id, :binary_id
    field :is_template, :boolean, default: false
    field :settings, :map, default: %{}

    has_many :groups, WorkflowService.Workflow.Group

    timestamps()
  end

  @doc false
  def changeset(board, attrs) do
    board
    |> cast(attrs, [:name, :description, :workspace_id, :owner_id, :is_template, :settings])
    |> validate_required([:name, :workspace_id, :owner_id])
    |> validate_length(:name, min: 1, max: 100)
    |> validate_length(:description, max: 500)
  end
end