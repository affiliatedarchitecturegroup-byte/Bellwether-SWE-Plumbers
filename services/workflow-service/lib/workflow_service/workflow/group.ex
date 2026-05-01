defmodule WorkflowService.Workflow.Group do
  use Ecto.Schema
  import Ecto.Changeset

  schema "groups" do
    field :name, :string
    field :color, :string
    field :position, :integer
    field :board_id, :binary_id

    belongs_to :board, WorkflowService.Workflow.Board
    has_many :items, WorkflowService.Workflow.Item

    timestamps()
  end

  @doc false
  def changeset(group, attrs) do
    group
    |> cast(attrs, [:name, :color, :position, :board_id])
    |> validate_required([:name, :board_id])
    |> validate_length(:name, min: 1, max: 50)
    |> validate_number(:position, greater_than_or_equal_to: 0)
  end
end