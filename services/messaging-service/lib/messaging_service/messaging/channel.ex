defmodule MessagingService.Messaging.Channel do
  use Ecto.Schema
  import Ecto.Changeset

  schema "channels" do
    field :name, :string
    field :description, :string
    field :channel_type, Ecto.Enum, values: [:public, :private, :direct]
    field :workspace_id, :binary_id
    field :creator_id, :binary_id
    field :is_archived, :boolean, default: false

    has_many :messages, MessagingService.Messaging.Message

    timestamps()
  end

  @doc false
  def changeset(channel, attrs) do
    channel
    |> cast(attrs, [:name, :description, :channel_type, :workspace_id, :creator_id, :is_archived])
    |> validate_required([:name, :channel_type, :workspace_id, :creator_id])
    |> validate_length(:name, min: 1, max: 80)
    |> validate_length(:description, max: 250)
    |> unique_constraint(:name, name: :channels_workspace_id_name_index)
  end
end